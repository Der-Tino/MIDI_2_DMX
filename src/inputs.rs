//! Everything that comes in besides the host's MIDI:
//!
//! - **Instance mode**: a *main* instance owns the patch and the outputs; a *trigger* instance
//!   sends nothing itself and only hands its hits (audio trigger, its track's MIDI) to the main
//!   instance – over OSC on 127.0.0.1, so it also works when the DAW runs plugins in separate
//!   processes.
//! - **Audio trigger**: an envelope follower on the plugin's audio input; a hit becomes a note.
//! - **OSC input**: `/midi2dmx/note`, `/midi2dmx/trigger`, `/<universe>/dmx/<channel>` …
//! - **MIDI devices** opened directly (midir), besides the DAW's MIDI.
//! - **DMX input routes**: Art-Net / sACN / OSC universes merged into ours (HTP, input wins,
//!   pass-through).
//!
//! Nothing here runs in the audio thread except [`AudioTrigger::process`] and [`Ring::push`],
//! both without locks or allocation.

use std::net::{Ipv4Addr, SocketAddrV4, UdpSocket};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicU8, AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock, Weak};

use crate::config::{InProto, InputRoute, DMX_SIZE};
use crate::i18n::t;
use crate::shared::Shared;
use crate::tf;

pub fn now_ms() -> u64 {
    static START: OnceLock<std::time::Instant> = OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed().as_millis() as u64
}

// ---------------------------------------------------------------------------
// instance settings (saved with the DAW project, per instance)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct InstanceCfg {
    /// false = main instance (patch + outputs), true = trigger instance (sends nothing itself)
    pub trigger: bool,
    /// shown in the main instance's list, e.g. "Kick"
    pub name: String,
    /// audio trigger on
    pub audio: bool,
    /// threshold in dBFS
    pub threshold_db: f32,
    /// no new hit within this time (ms)
    pub hold_ms: f32,
    /// how long the note stays on (ms)
    pub gate_ms: f32,
    /// MIDI channel (0-based) and note of a hit
    pub midi_ch: u8,
    pub note: u8,
    /// velocity follows how loud the hit is (else always full)
    pub dynamic: bool,
}

impl Default for InstanceCfg {
    fn default() -> Self {
        Self {
            trigger: false,
            name: String::new(),
            audio: false,
            threshold_db: -24.0,
            hold_ms: 80.0,
            gate_ms: 60.0,
            midi_ch: 0,
            note: 36,
            dynamic: true,
        }
    }
}

impl InstanceCfg {
    pub fn to_text(&self) -> String {
        format!(
            "mode={}\nname={}\naudio={}\nthreshold={}\nhold={}\ngate={}\nchannel={}\nnote={}\ndynamic={}\n",
            if self.trigger { "trigger" } else { "main" },
            self.name.replace('\n', " "),
            self.audio as u8,
            self.threshold_db,
            self.hold_ms,
            self.gate_ms,
            self.midi_ch + 1,
            self.note,
            self.dynamic as u8
        )
    }

    pub fn parse(text: &str) -> Self {
        let mut c = Self::default();
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            let v = v.trim();
            let f = |d: f32| v.parse::<f32>().ok().filter(|x| x.is_finite()).unwrap_or(d);
            match k.trim() {
                "mode" => c.trigger = v == "trigger",
                "name" => c.name = v.to_string(),
                "audio" => c.audio = v == "1",
                "threshold" => c.threshold_db = f(c.threshold_db).clamp(-60.0, 0.0),
                "hold" => c.hold_ms = f(c.hold_ms).clamp(10.0, 2000.0),
                "gate" => c.gate_ms = f(c.gate_ms).clamp(10.0, 2000.0),
                "channel" => c.midi_ch = v.parse::<u8>().ok().filter(|x| (1..=16).contains(x)).map_or(0, |x| x - 1),
                "note" => c.note = v.parse::<u8>().ok().filter(|x| *x < 128).unwrap_or(36),
                "dynamic" => c.dynamic = v == "1",
                _ => {}
            }
        }
        c
    }
}

/// The instance settings as atomics, for the audio thread
#[derive(Default)]
pub struct Live {
    pub trigger: AtomicBool,
    pub audio: AtomicBool,
    pub threshold_bits: AtomicU32,
    pub hold_bits: AtomicU32,
    pub gate_bits: AtomicU32,
    pub midi_ch: AtomicU8,
    pub note: AtomicU8,
    pub dynamic: AtomicBool,
    /// last block's peak in dBFS (for the meter)
    pub level_bits: AtomicU32,
    /// time of the last hit (ms) and how many so far
    pub hit_ms: AtomicU64,
    pub hits: AtomicU32,
}

impl Live {
    pub fn set(&self, c: &InstanceCfg) {
        self.trigger.store(c.trigger, Relaxed);
        self.audio.store(c.audio, Relaxed);
        self.threshold_bits.store(c.threshold_db.to_bits(), Relaxed);
        self.hold_bits.store(c.hold_ms.to_bits(), Relaxed);
        self.gate_bits.store(c.gate_ms.to_bits(), Relaxed);
        self.midi_ch.store(c.midi_ch, Relaxed);
        self.note.store(c.note, Relaxed);
        self.dynamic.store(c.dynamic, Relaxed);
    }

    pub fn level_db(&self) -> f32 {
        f32::from_bits(self.level_bits.load(Relaxed))
    }
}

// ---------------------------------------------------------------------------
// audio trigger (audio thread)
// ---------------------------------------------------------------------------

/// What the audio trigger wants to send in this block
#[derive(Clone, Copy)]
pub enum Hit {
    On(u8, u8, f32),
    Off(u8, u8),
}

/// Envelope follower with threshold, re-arm at −6 dB under it and a hold time
pub struct AudioTrigger {
    env: f32,
    armed: bool,
    since_hit: u64,
    /// samples until the note-off, 0 = no note on
    gate_left: u64,
    /// the note that is on (channel, note)
    on: Option<(u8, u8)>,
    sample_rate: f32,
}

impl Default for AudioTrigger {
    fn default() -> Self {
        Self { env: 0.0, armed: true, since_hit: u64::MAX / 2, gate_left: 0, on: None, sample_rate: 48000.0 }
    }
}

impl AudioTrigger {
    pub fn set_sample_rate(&mut self, sr: f32) {
        if sr.is_finite() && sr > 1000.0 {
            self.sample_rate = sr;
        }
    }

    /// One block. `frames` yields the peak (max |x| over the channels) of each sample frame.
    /// `out` gets at most two events (a note-off and a note-on).
    pub fn process(&mut self, live: &Live, frames: impl Iterator<Item = f32>, out: &mut [Option<Hit>; 2]) {
        *out = [None, None];
        let mut n_out = 0;
        let sr = self.sample_rate;
        // 50 ms release: fast enough for drums, smooth enough not to chatter
        let rel = (-1.0 / (sr * 0.05)).exp();
        let thr_db = f32::from_bits(live.threshold_bits.load(Relaxed));
        let thr = 10f32.powf(thr_db / 20.0);
        let rearm = thr * 0.5;
        let hold = (f32::from_bits(live.hold_bits.load(Relaxed)) * sr / 1000.0) as u64;
        let gate = ((f32::from_bits(live.gate_bits.load(Relaxed)) * sr / 1000.0) as u64).max(1);
        let enabled = live.audio.load(Relaxed);
        let mut peak = 0.0f32;
        for x in frames {
            self.env = if x > self.env { x } else { self.env * rel };
            peak = peak.max(x);
            self.since_hit = self.since_hit.saturating_add(1);
            if self.gate_left > 0 {
                self.gate_left -= 1;
                if self.gate_left == 0 {
                    if let Some((c, n)) = self.on.take() {
                        if n_out < 2 {
                            out[n_out] = Some(Hit::Off(c, n));
                            n_out += 1;
                        }
                    }
                }
            }
            if !self.armed && self.env < rearm {
                self.armed = true;
            }
            if enabled && self.armed && self.env >= thr && self.since_hit >= hold {
                self.armed = false;
                self.since_hit = 0;
                let ch = live.midi_ch.load(Relaxed) & 0x0F;
                let note = live.note.load(Relaxed) & 0x7F;
                // a running note ends first, so the fixture sees the new hit
                if let Some((c, n)) = self.on.take() {
                    if n_out < 2 {
                        out[n_out] = Some(Hit::Off(c, n));
                        n_out += 1;
                    }
                }
                let vel = if live.dynamic.load(Relaxed) {
                    // threshold → 30 %, 30 dB above → full
                    let db = 20.0 * self.env.max(1e-6).log10();
                    (0.3 + (db - thr_db) / 30.0 * 0.7).clamp(0.05, 1.0)
                } else {
                    1.0
                };
                if n_out < 2 {
                    out[n_out] = Some(Hit::On(ch, note, vel));
                    n_out += 1;
                }
                self.on = Some((ch, note));
                self.gate_left = gate;
                live.hit_ms.store(now_ms(), Relaxed);
                live.hits.fetch_add(1, Relaxed);
            }
        }
        let db = if peak > 1e-6 { 20.0 * peak.log10() } else { -96.0 };
        live.level_bits.store(db.to_bits(), Relaxed);
        if !enabled {
            if let Some((c, n)) = self.on.take() {
                self.gate_left = 0;
                if n_out < 2 {
                    out[n_out] = Some(Hit::Off(c, n));
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// ring: audio thread → sender thread (trigger instances)
// ---------------------------------------------------------------------------

const RING: usize = 256;

/// Single producer (audio thread), single consumer (sender thread). One event = one u32:
/// kind << 24 | channel << 16 | note << 8 | value. Full ring = event dropped (never blocks).
pub struct Ring {
    slots: [AtomicU32; RING],
    head: AtomicUsize,
    tail: AtomicUsize,
}

impl Default for Ring {
    fn default() -> Self {
        Self { slots: std::array::from_fn(|_| AtomicU32::new(0)), head: AtomicUsize::new(0), tail: AtomicUsize::new(0) }
    }
}

pub const EV_ON: u32 = 1;
pub const EV_OFF: u32 = 2;
pub const EV_AT: u32 = 3;
pub const EV_CC: u32 = 4;

impl Ring {
    pub fn push(&self, kind: u32, ch: u8, note: u8, value: u8) {
        let h = self.head.load(Relaxed);
        let t = self.tail.load(std::sync::atomic::Ordering::Acquire);
        if h.wrapping_sub(t) >= RING {
            return;
        }
        let v = (kind << 24) | ((ch as u32 & 0x0F) << 16) | ((note as u32 & 0x7F) << 8) | value as u32;
        self.slots[h % RING].store(v, Relaxed);
        self.head.store(h.wrapping_add(1), std::sync::atomic::Ordering::Release);
    }

    pub fn pop(&self) -> Option<(u32, u8, u8, u8)> {
        let t = self.tail.load(Relaxed);
        let h = self.head.load(std::sync::atomic::Ordering::Acquire);
        if t == h {
            return None;
        }
        let v = self.slots[t % RING].load(Relaxed);
        self.tail.store(t.wrapping_add(1), std::sync::atomic::Ordering::Release);
        Some((v >> 24, ((v >> 16) & 0x0F) as u8, ((v >> 8) & 0x7F) as u8, (v & 0xFF) as u8))
    }
}

// ---------------------------------------------------------------------------
// instance registry (this process)
// ---------------------------------------------------------------------------

fn registry() -> &'static Mutex<Vec<Weak<Shared>>> {
    static R: OnceLock<Mutex<Vec<Weak<Shared>>>> = OnceLock::new();
    R.get_or_init(|| Mutex::new(Vec::new()))
}

pub fn register(s: &Arc<Shared>) {
    if let Ok(mut v) = registry().lock() {
        v.retain(|w| w.strong_count() > 0);
        v.push(Arc::downgrade(s));
    }
}

/// Main instances in this process (a second one would send over the first)
pub fn main_instances() -> usize {
    registry()
        .lock()
        .map(|v| v.iter().filter_map(|w| w.upgrade()).filter(|s| !s.inst.trigger.load(Relaxed)).count())
        .unwrap_or(0)
}

/// Called by the monitor for every DMX packet it reads: hand it to the instances that route
/// this universe in
pub fn feed_network(proto: InProto, own: bool, universe: u16, data: &[u8]) {
    if own {
        return; // never our own output: that would be a loop
    }
    let Ok(v) = registry().lock() else { return };
    for s in v.iter().filter_map(|w| w.upgrade()) {
        if s.inst.trigger.load(Relaxed) || !s.has_routes.load(Relaxed) {
            continue;
        }
        let routes: Vec<InputRoute> = s.routes.read().map(|r| r.clone()).unwrap_or_default();
        for r in routes.iter().filter(|r| r.proto == proto && r.src_universe == universe) {
            s.feed_input(r.universe, r.mode, 0, data);
        }
    }
}

// ---------------------------------------------------------------------------
// OSC
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub enum OscArg {
    I(i32),
    F(f32),
    S(String),
}

impl OscArg {
    pub fn num(&self) -> Option<f32> {
        match self {
            OscArg::I(i) => Some(*i as f32),
            OscArg::F(f) => Some(*f),
            OscArg::S(s) => s.trim().parse().ok(),
        }
    }
}

fn osc_str(b: &[u8], pos: &mut usize) -> Option<String> {
    let rest = b.get(*pos..)?;
    let end = rest.iter().position(|&c| c == 0)?;
    let s = String::from_utf8_lossy(&rest[..end]).into_owned();
    *pos += (end / 4 + 1) * 4;
    Some(s)
}

/// Messages of one packet (bundles unpacked)
pub fn parse_osc(b: &[u8], out: &mut Vec<(String, Vec<OscArg>)>) {
    if out.len() > 4096 {
        return;
    }
    if b.starts_with(b"#bundle\0") {
        let mut p = 16;
        while p + 4 <= b.len() {
            let n = u32::from_be_bytes([b[p], b[p + 1], b[p + 2], b[p + 3]]) as usize;
            p += 4;
            if p + n > b.len() {
                break;
            }
            parse_osc(&b[p..p + n], out);
            p += n;
        }
        return;
    }
    let mut p = 0;
    let Some(addr) = osc_str(b, &mut p) else { return };
    if !addr.starts_with('/') {
        return;
    }
    let tags = osc_str(b, &mut p).unwrap_or_default();
    let mut args = Vec::new();
    for t in tags.chars().skip_while(|c| *c == ',') {
        match t {
            'i' => {
                let Some(x) = b.get(p..p + 4) else { break };
                args.push(OscArg::I(i32::from_be_bytes([x[0], x[1], x[2], x[3]])));
                p += 4;
            }
            'f' => {
                let Some(x) = b.get(p..p + 4) else { break };
                args.push(OscArg::F(f32::from_be_bytes([x[0], x[1], x[2], x[3]])));
                p += 4;
            }
            's' => match osc_str(b, &mut p) {
                Some(s) => args.push(OscArg::S(s)),
                None => break,
            },
            'T' => args.push(OscArg::I(1)),
            'F' => args.push(OscArg::I(0)),
            _ => break,
        }
    }
    out.push((addr, args));
}

/// Build an OSC message with int/string arguments
pub fn osc_msg(addr: &str, args: &[OscArg]) -> Vec<u8> {
    fn pad(v: &mut Vec<u8>) {
        let n = 4 - v.len() % 4;
        v.extend(std::iter::repeat(0).take(n));
    }
    let mut m = addr.as_bytes().to_vec();
    pad(&mut m);
    let mut tags = String::from(",");
    for a in args {
        tags.push(match a {
            OscArg::I(_) => 'i',
            OscArg::F(_) => 'f',
            OscArg::S(_) => 's',
        });
    }
    m.extend_from_slice(tags.as_bytes());
    pad(&mut m);
    for a in args {
        match a {
            OscArg::I(i) => m.extend_from_slice(&i.to_be_bytes()),
            OscArg::F(f) => m.extend_from_slice(&f.to_be_bytes()),
            OscArg::S(s) => {
                m.extend_from_slice(s.as_bytes());
                pad(&mut m);
            }
        }
    }
    m
}

/// A sender of hits that the main instance has seen recently
#[derive(Clone, Debug)]
pub struct SourceSeen {
    pub name: String,
    pub last_ms: u64,
    pub count: u32,
}

/// The OSC input of a main instance; lives in the sender thread and is polled every tick
#[derive(Default)]
pub struct OscIn {
    sock: Option<UdpSocket>,
    bound: Option<(bool, u16)>,
    retry_ms: u64,
    buf: Vec<u8>,
}

impl OscIn {
    /// Open/close/re-bind as the settings say. `external` = also from other devices.
    pub fn reconcile(&mut self, shared: &Shared, want: Option<(bool, u16)>) {
        if want == self.bound && (self.sock.is_some() || now_ms() < self.retry_ms) {
            return;
        }
        if want != self.bound {
            self.sock = None;
            self.bound = want;
        }
        let Some((external, port)) = want else {
            set_status(&shared.osc_status, String::new());
            return;
        };
        let ip = if external { Ipv4Addr::UNSPECIFIED } else { Ipv4Addr::LOCALHOST };
        match UdpSocket::bind(SocketAddrV4::new(ip, port)) {
            Ok(s) => {
                let _ = s.set_nonblocking(true);
                self.sock = Some(s);
                set_status(
                    &shared.osc_status,
                    if external {
                        tf!("hört auf Port {port} (alle Geräte im Netz)", "listening on port {port} (all devices on the network)")
                    } else {
                        tf!("hört auf Port {port} (nur dieser Rechner)", "listening on port {port} (this computer only)")
                    },
                );
            }
            Err(e) => {
                self.retry_ms = now_ms() + 3000;
                set_status(
                    &shared.osc_status,
                    tf!(
                        "⚠ Port {port} belegt ({e}) – läuft schon eine Hauptinstanz oder ein anderes OSC-Programm?",
                        "⚠ port {port} in use ({e}) – is another main instance or OSC program running?"
                    ),
                );
            }
        }
    }

    pub fn poll(&mut self, shared: &Shared) {
        let Some(sock) = self.sock.as_ref() else { return };
        if self.buf.len() < 65536 {
            self.buf.resize(65536, 0);
        }
        let mut msgs = Vec::new();
        // at most 512 packets per tick: a flood can't stall the sender
        for _ in 0..512 {
            match sock.recv_from(&mut self.buf) {
                Ok((n, _)) => parse_osc(&self.buf[..n], &mut msgs),
                Err(_) => break,
            }
        }
        for (addr, args) in msgs {
            handle_osc(shared, &addr, &args);
        }
    }
}

fn set_status(m: &Mutex<String>, s: String) {
    if let Ok(mut g) = m.lock() {
        if *g != s {
            *g = s;
        }
    }
}

fn arg_note(args: &[OscArg], i: usize) -> Option<u8> {
    args.get(i)?.num().filter(|x| (0.0..128.0).contains(x)).map(|x| x as u8)
}

/// velocity: 0–127 as int, 0–1 as float
fn arg_vel(a: Option<&OscArg>) -> f32 {
    match a {
        Some(OscArg::F(f)) if *f <= 1.0 => f.clamp(0.0, 1.0),
        Some(a) => (a.num().unwrap_or(127.0) / 127.0).clamp(0.0, 1.0),
        None => 1.0,
    }
}

pub fn handle_osc(shared: &Shared, addr: &str, args: &[OscArg]) {
    let lower = addr.to_ascii_lowercase();
    match lower.as_str() {
        // /midi2dmx/note <MIDI channel 1–16> <note> [velocity, 0 = off]
        "/midi2dmx/note" => {
            let (Some(ch), Some(n)) = (arg_note(args, 0), arg_note(args, 1)) else { return };
            let ch = ch.clamp(1, 16) - 1;
            let v = arg_vel(args.get(2));
            if v > 0.0 {
                shared.note_on(ch, n, v)
            } else {
                shared.note_off(ch, n)
            }
        }
        // from trigger instances: <name> <kind> <channel 1–16> <note> <value 0–127>
        "/midi2dmx/trigger" => {
            let name = match args.first() {
                Some(OscArg::S(s)) => s.clone(),
                _ => return,
            };
            let kind = args.get(1).and_then(OscArg::num).unwrap_or(0.0) as u32;
            let (Some(ch), Some(n)) = (arg_note(args, 2), arg_note(args, 3)) else { return };
            let ch = ch.clamp(1, 16) - 1;
            let v = args.get(4).and_then(OscArg::num).unwrap_or(127.0).clamp(0.0, 127.0) / 127.0;
            match kind {
                EV_ON if v > 0.0 => shared.note_on(ch, n, v),
                EV_ON | EV_OFF => shared.note_off(ch, n),
                EV_AT => shared.pressure(ch, n, v),
                EV_CC => shared.cc(ch, n),
                _ => {}
            }
            if kind == EV_ON {
                if let Ok(mut l) = shared.sources_seen.lock() {
                    let now = now_ms();
                    match l.iter_mut().find(|s| s.name == name) {
                        Some(s) => {
                            s.last_ms = now;
                            s.count += 1;
                        }
                        None if l.len() < 64 => l.push(SourceSeen { name, last_ms: now, count: 1 }),
                        None => {}
                    }
                }
            }
        }
        // a trigger instance says hello (also without hits)
        "/midi2dmx/hello" => {
            if let Some(OscArg::S(name)) = args.first() {
                if let Ok(mut l) = shared.sources_seen.lock() {
                    if !l.iter().any(|s| &s.name == name) && l.len() < 64 {
                        l.push(SourceSeen { name: name.clone(), last_ms: 0, count: 0 });
                    }
                }
            }
        }
        "/midi2dmx/master" => {
            if let Some(v) = args.first().and_then(OscArg::num) {
                shared.set_master(if v > 1.0 { v / 100.0 } else { v });
            }
        }
        "/midi2dmx/blackout" => {
            if let Some(v) = args.first().and_then(OscArg::num) {
                shared.blackout_on.store(v > 0.5, Relaxed);
            }
        }
        _ => {
            // /<universe>/dmx/<channel> <0–1>  (QLC+ counts both from 0)
            let mut it = lower.trim_start_matches('/').split('/');
            let (Some(u), Some("dmx"), Some(c), None) = (it.next(), it.next(), it.next(), it.next()) else { return };
            let (Ok(u), Ok(c)) = (u.parse::<u16>(), c.parse::<usize>()) else { return };
            if c >= DMX_SIZE {
                return;
            }
            let Some(v) = args.first().and_then(OscArg::num) else { return };
            let v = if matches!(args.first(), Some(OscArg::F(_))) { (v.clamp(0.0, 1.0) * 255.0).round() } else { v.clamp(0.0, 255.0) } as u8;
            let routes: Vec<InputRoute> = shared.routes.read().map(|r| r.clone()).unwrap_or_default();
            for r in routes.iter().filter(|r| r.proto == InProto::Osc && r.src_universe == u) {
                shared.feed_input(r.universe, r.mode, c, &[v]);
            }
        }
    }
}

/// A trigger instance: hand the events of the ring to the main instance on this computer
#[derive(Default)]
pub struct OscOut {
    sock: Option<UdpSocket>,
    hello_ms: u64,
}

impl OscOut {
    pub fn drain(&mut self, shared: &Shared, port: u16, name: &str) {
        if self.sock.is_none() {
            self.sock = UdpSocket::bind(SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0)).ok();
        }
        let Some(sock) = self.sock.as_ref() else {
            while shared.ring.pop().is_some() {}
            return;
        };
        let dest = SocketAddrV4::new(Ipv4Addr::LOCALHOST, port);
        let name = if name.trim().is_empty() { t("Trigger", "Trigger").to_string() } else { name.trim().to_string() };
        let now = now_ms();
        if now >= self.hello_ms {
            self.hello_ms = now + 2000;
            let _ = sock.send_to(&osc_msg("/midi2dmx/hello", &[OscArg::S(name.clone())]), dest);
        }
        while let Some((kind, ch, note, v)) = shared.ring.pop() {
            let m = osc_msg(
                "/midi2dmx/trigger",
                &[OscArg::S(name.clone()), OscArg::I(kind as i32), OscArg::I(ch as i32 + 1), OscArg::I(note as i32), OscArg::I(v as i32)],
            );
            let _ = sock.send_to(&m, dest);
        }
    }
}

// ---------------------------------------------------------------------------
// MIDI devices (midir)
// ---------------------------------------------------------------------------

/// Names of the MIDI inputs of this computer (for the list in the window)
pub fn midi_device_names() -> Result<Vec<String>, String> {
    let mi = midir::MidiInput::new("MIDI2DMX scan").map_err(|e| e.to_string())?;
    Ok(mi.ports().iter().filter_map(|p| mi.port_name(p).ok()).collect())
}

/// Open MIDI devices of a main instance; lives in the sender thread
#[derive(Default)]
pub struct MidiDevs {
    open: Vec<(String, midir::MidiInputConnection<()>)>,
    wanted: Vec<String>,
    retry_ms: u64,
}

impl MidiDevs {
    pub fn reconcile(&mut self, shared: &Arc<Shared>, wanted: &[String]) {
        let changed = wanted != self.wanted.as_slice();
        if !changed && (now_ms() < self.retry_ms || self.open.len() == wanted.len()) {
            return;
        }
        if changed {
            self.wanted = wanted.to_vec();
            self.open.retain(|(w, _)| wanted.contains(w));
        }
        self.retry_ms = now_ms() + 3000;
        let mut status: Vec<(String, bool, String)> = Vec::new();
        for w in wanted {
            if self.open.iter().any(|(x, _)| x == w) {
                status.push((w.clone(), true, t("offen", "open").into()));
                continue;
            }
            let res = (|| -> Result<midir::MidiInputConnection<()>, String> {
                let mut mi = midir::MidiInput::new("MIDI2DMX").map_err(|e| e.to_string())?;
                mi.ignore(midir::Ignore::All);
                let ports = mi.ports();
                let lw = w.to_lowercase();
                let port = ports
                    .iter()
                    .find(|p| mi.port_name(p).map(|n| n.to_lowercase().contains(&lw)).unwrap_or(false))
                    .ok_or_else(|| t("nicht angeschlossen", "not connected").to_string())?
                    .clone();
                let sh = shared.clone();
                mi.connect(&port, "MIDI2DMX in", move |_, msg, _| midi_bytes(&sh, msg), ())
                    .map_err(|e| tf!("lässt sich nicht öffnen – hat die DAW es schon offen? ({e})", "can't be opened – does the DAW have it open already? ({e})"))
            })();
            match res {
                Ok(c) => {
                    self.open.push((w.clone(), c));
                    status.push((w.clone(), true, t("offen", "open").into()));
                }
                Err(e) => status.push((w.clone(), false, e)),
            }
        }
        if let Ok(mut g) = shared.midi_dev_status.lock() {
            *g = status;
        }
    }

    pub fn close_all(&mut self, shared: &Shared) {
        if !self.open.is_empty() || !self.wanted.is_empty() {
            self.open.clear();
            self.wanted.clear();
            if let Ok(mut g) = shared.midi_dev_status.lock() {
                g.clear();
            }
        }
    }
}

/// Raw MIDI bytes from a device → the same paths as the DAW's MIDI
fn midi_bytes(shared: &Shared, msg: &[u8]) {
    let Some(&st) = msg.first() else { return };
    let ch = st & 0x0F;
    let d1 = msg.get(1).copied().unwrap_or(0) & 0x7F;
    let d2 = msg.get(2).copied().unwrap_or(0) & 0x7F;
    match st & 0xF0 {
        0x90 if d2 > 0 => shared.note_on(ch, d1, d2 as f32 / 127.0),
        0x90 | 0x80 => shared.note_off(ch, d1),
        0xA0 => shared.pressure(ch, d1, d2 as f32 / 127.0),
        0xB0 => shared.cc(ch, d1),
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// tempo
// ---------------------------------------------------------------------------

/// Tempo as the plugin uses it: the host's, or the fixed one from the settings
pub fn bpm(shared: &Shared, fixed: Option<f32>) -> Option<f32> {
    if let Some(f) = fixed {
        return Some(f);
    }
    let b = f32::from_bits(shared.tempo_bits.load(Relaxed));
    (b > 1.0).then_some(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn osc_roundtrip() {
        let m = osc_msg("/midi2dmx/trigger", &[OscArg::S("Kick".into()), OscArg::I(1), OscArg::I(10), OscArg::I(36), OscArg::I(100)]);
        let mut v = Vec::new();
        parse_osc(&m, &mut v);
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].0, "/midi2dmx/trigger");
        assert_eq!(v[0].1[0], OscArg::S("Kick".into()));
        assert_eq!(v[0].1[4], OscArg::I(100));
    }

    #[test]
    fn instance_cfg_roundtrip() {
        let c = InstanceCfg { trigger: true, name: "Snare".into(), audio: true, threshold_db: -18.0, note: 38, midi_ch: 9, ..Default::default() };
        assert_eq!(InstanceCfg::parse(&c.to_text()), c);
    }

    #[test]
    fn ring_keeps_order() {
        let r = Ring::default();
        r.push(EV_ON, 1, 36, 100);
        r.push(EV_OFF, 1, 36, 0);
        assert_eq!(r.pop(), Some((EV_ON, 1, 36, 100)));
        assert_eq!(r.pop(), Some((EV_OFF, 1, 36, 0)));
        assert_eq!(r.pop(), None);
    }

    #[test]
    fn audio_trigger_fires_once_per_hit() {
        let live = Live::default();
        live.set(&InstanceCfg { audio: true, threshold_db: -20.0, hold_ms: 50.0, gate_ms: 10.0, ..Default::default() });
        let mut a = AudioTrigger::default();
        a.set_sample_rate(1000.0);
        let mut out = [None, None];
        // silence, then a loud burst
        a.process(&live, std::iter::repeat(0.0).take(100), &mut out);
        assert!(out.iter().all(Option::is_none));
        a.process(&live, std::iter::repeat(0.8).take(20), &mut out);
        assert!(matches!(out[0], Some(Hit::On(0, 36, _))));
        assert_eq!(live.hits.load(Relaxed), 1);
    }
}
