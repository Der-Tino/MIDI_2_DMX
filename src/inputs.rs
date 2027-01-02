//! Everything that comes in besides the MIDI of the plugin's own track:
//!
//! - **Instance role**: the *main instance* owns the patch and the outputs; an *audio trigger
//!   instance* sends nothing itself and only hands its hits to the main instance – OSC on
//!   127.0.0.1 (the local trigger port), so it also works when the DAW runs plugins in separate
//!   processes. Every trigger instance says hello once a second; the main one lists them.
//! - **Audio trigger**: an envelope follower with two thresholds (on / off = hysteresis) and a
//!   hold-off time. A hit is on/off plus a strength – what it drives is set in the routing.
//! - **Routing** ([`Router`], main instance): source → target, momentary / one-shot / latch.
//!   Only what is routed has an effect.
//! - **OSC input device**, **MIDI devices**, **DMX input routes**, **tempo pulses**.
//!
//! In the audio thread only [`AudioTrigger::process`] and [`Ring::push`] run – no locks, no
//! allocation.

use std::collections::VecDeque;
use std::net::{Ipv4Addr, SocketAddrV4, UdpSocket};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock, Weak};

use crate::config::{HitMode, InProto, InputRoute, Show, Source, Target, Wire, DMX_SIZE};
use crate::i18n::t;
use crate::shared::Shared;
use crate::tf;

pub fn now_ms() -> u64 {
    static START: OnceLock<std::time::Instant> = OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed().as_millis() as u64
}

/// A new hidden ID for a trigger instance (never shown, never typed)
pub fn new_id() -> String {
    use std::hash::{BuildHasher, Hasher};
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    h.write_u128(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0));
    h.write_usize(&h as *const _ as usize);
    format!("{:012x}", h.finish() & 0xFFFF_FFFF_FFFF)
}

// ---------------------------------------------------------------------------
// instance settings (saved with the DAW project, per instance)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct InstanceCfg {
    /// false = main instance (patch + outputs), true = audio trigger instance
    pub trigger: bool,
    /// hidden ID (made once), keeps the routing when the instance is renamed
    pub id: String,
    /// shown in the main instance's list, e.g. "Kick"
    pub name: String,
    /// audio trigger on
    pub audio: bool,
    /// hit on above this (dBFS)
    pub on_db: f32,
    /// hit off again below this (dBFS) – the gap is the hysteresis
    pub off_db: f32,
    /// no new hit within this time (ms)
    pub hold_ms: f32,
}

impl Default for InstanceCfg {
    fn default() -> Self {
        Self { trigger: false, id: String::new(), name: String::new(), audio: true, on_db: -24.0, off_db: -36.0, hold_ms: 80.0 }
    }
}

impl InstanceCfg {
    pub fn to_text(&self) -> String {
        format!(
            "mode={}\nid={}\nname={}\naudio={}\non={}\noff={}\nhold={}\n",
            if self.trigger { "trigger" } else { "main" },
            self.id,
            self.name.replace('\n', " "),
            self.audio as u8,
            self.on_db,
            self.off_db,
            self.hold_ms,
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
                "id" => c.id = v.chars().filter(|c| c.is_ascii_alphanumeric()).take(32).collect(),
                "name" => c.name = v.to_string(),
                "audio" => c.audio = v == "1",
                // rc.2 had one threshold
                "on" | "threshold" => c.on_db = f(c.on_db).clamp(-60.0, 0.0),
                "off" => c.off_db = f(c.off_db).clamp(-72.0, 0.0),
                "hold" => c.hold_ms = f(c.hold_ms).clamp(10.0, 2000.0),
                _ => {}
            }
        }
        c.off_db = c.off_db.min(c.on_db);
        if c.id.is_empty() {
            c.id = new_id();
        }
        c
    }
}

/// The instance settings as atomics, for the audio thread
#[derive(Default)]
pub struct Live {
    pub trigger: AtomicBool,
    pub audio: AtomicBool,
    pub on_bits: AtomicU32,
    pub off_bits: AtomicU32,
    pub hold_bits: AtomicU32,
    /// last block's peak in dBFS (for the meter)
    pub level_bits: AtomicU32,
    /// time of the last hit (ms), how many so far, and whether a hit is on right now
    pub hit_ms: AtomicU64,
    pub hits: AtomicU32,
    pub hit_on: AtomicBool,
}

impl Live {
    pub fn set(&self, c: &InstanceCfg) {
        self.trigger.store(c.trigger, Relaxed);
        self.audio.store(c.audio, Relaxed);
        self.on_bits.store(c.on_db.to_bits(), Relaxed);
        self.off_bits.store(c.off_db.min(c.on_db).to_bits(), Relaxed);
        self.hold_bits.store(c.hold_ms.to_bits(), Relaxed);
    }

    pub fn level_db(&self) -> f32 {
        f32::from_bits(self.level_bits.load(Relaxed))
    }
}

// ---------------------------------------------------------------------------
// audio trigger (audio thread)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hit {
    /// on, with the strength 0–1
    On(f32),
    Off,
}

/// Envelope follower: on above the upper threshold (after the hold-off), off below the lower
pub struct AudioTrigger {
    env: f32,
    on: bool,
    since_hit: u64,
    sample_rate: f32,
}

impl Default for AudioTrigger {
    fn default() -> Self {
        Self { env: 0.0, on: false, since_hit: u64::MAX / 2, sample_rate: 48000.0 }
    }
}

impl AudioTrigger {
    pub fn set_sample_rate(&mut self, sr: f32) {
        if sr.is_finite() && sr >= 1000.0 {
            self.sample_rate = sr;
        }
    }

    /// One block. `frames` yields the peak (max |x| over the channels) of each sample frame.
    /// `out` gets at most two events (an off and an on).
    pub fn process(&mut self, live: &Live, frames: impl Iterator<Item = f32>, out: &mut [Option<Hit>; 2]) {
        *out = [None, None];
        let mut n_out = 0;
        let mut emit = |h: Hit, out: &mut [Option<Hit>; 2]| {
            if n_out < 2 {
                out[n_out] = Some(h);
                n_out += 1;
            }
        };
        let sr = self.sample_rate;
        // 30 ms release: fast enough for drums, smooth enough not to chatter
        let rel = (-1.0 / (sr * 0.03)).exp();
        let on_db = f32::from_bits(live.on_bits.load(Relaxed));
        let on_thr = 10f32.powf(on_db / 20.0);
        let off_thr = 10f32.powf(f32::from_bits(live.off_bits.load(Relaxed)) / 20.0).min(on_thr);
        let hold = (f32::from_bits(live.hold_bits.load(Relaxed)) * sr / 1000.0) as u64;
        let enabled = live.audio.load(Relaxed);
        let mut peak = 0.0f32;
        for x in frames {
            self.env = if x > self.env { x } else { self.env * rel };
            peak = peak.max(x);
            self.since_hit = self.since_hit.saturating_add(1);
            if self.on && self.env < off_thr {
                self.on = false;
                live.hit_on.store(false, Relaxed);
                emit(Hit::Off, out);
            }
            if enabled && !self.on && self.env >= on_thr && self.since_hit >= hold {
                self.on = true;
                self.since_hit = 0;
                // upper threshold → 30 %, 30 dB above it → full
                let db = 20.0 * self.env.max(1e-6).log10();
                let vel = (0.3 + (db - on_db) / 30.0 * 0.7).clamp(0.05, 1.0);
                emit(Hit::On(vel), out);
                live.hit_ms.store(now_ms(), Relaxed);
                live.hits.fetch_add(1, Relaxed);
                live.hit_on.store(true, Relaxed);
            }
        }
        let db = if peak > 1e-6 { 20.0 * peak.log10() } else { -96.0 };
        live.level_bits.store(db.to_bits(), Relaxed);
        if !enabled && self.on {
            self.on = false;
            live.hit_on.store(false, Relaxed);
            emit(Hit::Off, out);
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
        // the host calls initialize() again on every re-activation (offline/online, new sample
        // rate): the same instance must not count twice
        if !v.iter().any(|w| std::ptr::eq(w.as_ptr(), Arc::as_ptr(s))) {
            v.push(Arc::downgrade(s));
        }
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

/// A trigger instance as the main instance sees it
#[derive(Clone, Debug)]
pub struct SourceSeen {
    pub id: String,
    pub name: String,
    /// last hello (ms), 0 = never
    pub hello_ms: u64,
    pub last_hit_ms: u64,
    pub hits: u32,
    pub bypassed: bool,
}

impl SourceSeen {
    /// still saying hello?
    pub fn alive(&self, now: u64) -> bool {
        self.hello_ms > 0 && now.saturating_sub(self.hello_ms) < 3000
    }
}

/// Something the sender thread hands to the router
#[derive(Clone, Debug)]
pub enum Event {
    /// a trigger instance (id) or the own audio (id = "") hit on/off
    Hit { id: String, on: Option<f32> },
    /// a note from a MIDI device (its wanted name) or OSC (name = None)
    Note { device: Option<String>, ch: u8, note: u8, vel: f32 },
}

/// A UDP socket polled every tick of the sender thread
#[derive(Default)]
pub struct OscIn {
    sock: Option<UdpSocket>,
    bound: Option<(Ipv4Addr, u16)>,
    retry_ms: u64,
    buf: Vec<u8>,
}

impl OscIn {
    /// Open/close/re-bind; returns an error text when the port is taken
    pub fn reconcile(&mut self, want: Option<(Ipv4Addr, u16)>) -> Option<String> {
        if want == self.bound && (self.sock.is_some() || now_ms() < self.retry_ms) {
            return None;
        }
        if want != self.bound {
            self.sock = None;
            self.bound = want;
        }
        let (ip, port) = want?;
        match UdpSocket::bind(SocketAddrV4::new(ip, port)) {
            Ok(s) => {
                let _ = s.set_nonblocking(true);
                self.sock = Some(s);
                None
            }
            Err(e) => {
                self.retry_ms = now_ms() + 3000;
                Some(e.to_string())
            }
        }
    }

    pub fn is_open(&self) -> bool {
        self.sock.is_some()
    }

    pub fn poll(&mut self, out: &mut Vec<(String, Vec<OscArg>)>) {
        let Some(sock) = self.sock.as_ref() else { return };
        if self.buf.len() < 65536 {
            self.buf.resize(65536, 0);
        }
        // at most 512 packets per tick: a flood can't stall the sender
        for _ in 0..512 {
            match sock.recv_from(&mut self.buf) {
                Ok((n, _)) => parse_osc(&self.buf[..n], out),
                Err(_) => break,
            }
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

/// The local trigger port: only hello and hit from trigger instances
pub fn handle_trigger_bus(shared: &Shared, addr: &str, args: &[OscArg], events: &mut Vec<Event>) {
    let s = |i: usize| match args.get(i) {
        Some(OscArg::S(x)) => Some(x.clone()),
        _ => None,
    };
    let (Some(id), Some(name)) = (s(0), s(1)) else { return };
    let now = now_ms();
    let Ok(mut l) = shared.sources_seen.lock() else { return };
    let idx = match l.iter().position(|x| x.id == id) {
        Some(i) => i,
        None if l.len() < 64 => {
            l.push(SourceSeen { id: id.clone(), name: name.clone(), hello_ms: 0, last_hit_ms: 0, hits: 0, bypassed: false });
            l.len() - 1
        }
        None => return,
    };
    let e = &mut l[idx];
    e.name = name;
    e.hello_ms = now;
    match addr {
        // /midi2dmx/hello <id> <name> <bypassed 0|1>
        "/midi2dmx/hello" => e.bypassed = args.get(2).and_then(OscArg::num).unwrap_or(0.0) > 0.5,
        // /midi2dmx/hit <id> <name> <on 0|1> <strength 0–1>
        "/midi2dmx/hit" => {
            let on = args.get(2).and_then(OscArg::num).unwrap_or(0.0) > 0.5;
            let v = args.get(3).and_then(OscArg::num).unwrap_or(1.0).clamp(0.0, 1.0);
            if on {
                e.last_hit_ms = now;
                e.hits += 1;
            }
            events.push(Event::Hit { id, on: on.then_some(v) });
        }
        _ => {}
    }
}

/// The OSC input device (from the network): notes, master, blackout, DMX values
pub fn handle_osc_device(shared: &Shared, addr: &str, args: &[OscArg], events: &mut Vec<Event>) {
    let lower = addr.to_ascii_lowercase();
    match lower.as_str() {
        // /midi2dmx/note <MIDI channel 1–16> <note> [velocity, 0 = off]
        "/midi2dmx/note" => {
            let (Some(ch), Some(n)) = (arg_note(args, 0), arg_note(args, 1)) else { return };
            events.push(Event::Note { device: None, ch: ch.clamp(1, 16) - 1, note: n, vel: arg_vel(args.get(2)) });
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
            // /<universe>/dmx/<channel> <0–1>  (QLC+ counts both from 0) – needs a DMX input route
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

/// An audio trigger instance: say hello once a second, hand the hits of the ring over
#[derive(Default)]
pub struct OscOut {
    sock: Option<UdpSocket>,
    hello_ms: u64,
}

impl OscOut {
    pub fn drain(&mut self, shared: &Shared, port: u16) {
        if self.sock.is_none() {
            self.sock = UdpSocket::bind(SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0)).ok();
        }
        let Some(sock) = self.sock.as_ref() else {
            while shared.ring.pop().is_some() {}
            return;
        };
        let c = shared.instance();
        let dest = SocketAddrV4::new(Ipv4Addr::LOCALHOST, port);
        let name = if c.name.trim().is_empty() { "Trigger".to_string() } else { c.name.trim().to_string() };
        let now = now_ms();
        if now >= self.hello_ms {
            self.hello_ms = now + 1000;
            let by = shared.bypassed.load(Relaxed) as i32;
            let _ = sock.send_to(&osc_msg("/midi2dmx/hello", &[OscArg::S(c.id.clone()), OscArg::S(name.clone()), OscArg::I(by)]), dest);
        }
        while let Some((kind, _, _, v)) = shared.ring.pop() {
            let on = (kind == EV_ON) as i32;
            let m = osc_msg(
                "/midi2dmx/hit",
                &[OscArg::S(c.id.clone()), OscArg::S(name.clone()), OscArg::I(on), OscArg::F(v as f32 / 127.0)],
            );
            let _ = sock.send_to(&m, dest);
        }
    }
}

// ---------------------------------------------------------------------------
// routing (main instance, sender thread)
// ---------------------------------------------------------------------------

/// The routing, resolved against the patch: each wire with the notes its target reaches
#[derive(Default)]
pub struct Router {
    wires: Vec<(Wire, Vec<(u8, u8)>)>,
    /// wire is on (for latch / momentary bookkeeping)
    on: Vec<bool>,
    /// one-shot / tempo: switch off at this time (ms), 0 = nothing pending
    off_at: Vec<u64>,
    /// tempo: index of the last pulse
    pulse: Vec<i64>,
    /// fixed tempo: own beat clock (also when the host plays but gives no beat position)
    beats: f64,
    /// last beat position from the host and when it last moved (ms)
    host_beats: f64,
    host_moved_ms: u64,
    last_ms: u64,
    external: bool,
}

/// The notes of a target in this patch (group / device: the brightness channels)
pub fn target_notes(show: &Show, dst: &Target) -> Vec<(u8, u8)> {
    let mut v = Vec::new();
    let mut add_fixture = |f: &crate::config::PatchedFixture, v: &mut Vec<(u8, u8)>| {
        for c in 0..f.channels.len() {
            if f.master_affects(c) {
                if let Some(n) = show.midi_for(f.universe, f.slot(c)) {
                    if !v.contains(&n) {
                        v.push(n);
                    }
                }
            }
        }
    };
    match dst {
        Target::Group(g) => {
            for f in show.fixtures.iter().filter(|f| &f.group == g) {
                add_fixture(f, &mut v);
            }
        }
        Target::Device(d) => {
            for f in show.fixtures.iter().filter(|f| &f.name == d) {
                add_fixture(f, &mut v);
            }
        }
        Target::Note(c, n) => v.push((*c, *n)),
        Target::Midi => {}
    }
    v
}

impl Router {
    pub fn load(&mut self, show: &Show, shared: &Shared) {
        // whatever was on goes off first
        self.all_off(shared);
        self.external = show.inputs.external;
        self.wires = show.inputs.wires.iter().map(|w| (w.clone(), target_notes(show, &w.dst))).collect();
        let n = self.wires.len();
        self.on = vec![false; n];
        self.off_at = vec![0; n];
        self.pulse = vec![i64::MIN; n];
    }

    fn all_off(&mut self, shared: &Shared) {
        for i in 0..self.wires.len() {
            if self.on[i] {
                self.fire(shared, i, None);
            }
        }
    }

    fn fire(&mut self, shared: &Shared, i: usize, on: Option<f32>) {
        let (w, notes) = &self.wires[i];
        match on {
            Some(v) => {
                let v = w.level.map_or(v, |p| p as f32 / 100.0).clamp(0.0, 1.0);
                for &(c, n) in notes {
                    shared.note_on(c, n, v.max(1.0 / 127.0));
                }
                self.on[i] = true;
            }
            None => {
                for &(c, n) in notes {
                    shared.note_off(c, n);
                }
                self.on[i] = false;
                self.off_at[i] = 0;
            }
        }
    }

    /// A source switched on (strength) or off
    fn trigger(&mut self, shared: &Shared, i: usize, on: Option<f32>, now: u64) {
        match (self.wires[i].0.mode, on) {
            (HitMode::Momentary, x) => self.fire(shared, i, x),
            (HitMode::OneShot(ms), Some(v)) => {
                self.fire(shared, i, Some(v));
                self.off_at[i] = now + ms as u64;
            }
            (HitMode::OneShot(_), None) => {}
            (HitMode::Latch, Some(v)) => {
                if self.on[i] {
                    self.fire(shared, i, None)
                } else {
                    self.fire(shared, i, Some(v))
                }
            }
            (HitMode::Latch, None) => {}
        }
    }

    pub fn event(&mut self, shared: &Shared, ev: &Event) {
        if !self.external {
            return; // "Allow external input" is off: nothing from outside acts
        }
        let now = now_ms();
        for i in 0..self.wires.len() {
            let w = &self.wires[i].0;
            match (ev, &w.src) {
                (Event::Hit { id, on }, Source::Trigger { id: wid, .. }) if !id.is_empty() && id == wid => self.trigger(shared, i, *on, now),
                (Event::Hit { id, on }, Source::OwnAudio) if id.is_empty() => self.trigger(shared, i, *on, now),
                (Event::Note { device, ch, note, vel }, src) => {
                    let filter = match (device, src) {
                        (Some(d), Source::MidiDevice { name, note: f }) if d == name => Some(*f),
                        (None, Source::Osc { note: f }) => Some(*f),
                        _ => None,
                    };
                    let Some(filter) = filter else { continue };
                    if filter.is_some_and(|(c, n)| c != *ch || n != *note) {
                        continue;
                    }
                    if w.dst == Target::Midi {
                        // like the DAW's MIDI: through the channel mapping
                        if *vel > 0.0 {
                            shared.note_on(*ch, *note, *vel)
                        } else {
                            shared.note_off(*ch, *note)
                        }
                    } else {
                        self.trigger(shared, i, (*vel > 0.0).then_some(*vel), now);
                    }
                }
                _ => {}
            }
        }
    }

    /// Every tick: one-shots that end, tempo pulses
    pub fn tick(&mut self, shared: &Shared, fixed_bpm: Option<f32>) {
        let now = now_ms();
        let dt = now.saturating_sub(self.last_ms) as f64 / 1000.0;
        self.last_ms = now;
        for i in 0..self.wires.len() {
            if self.off_at[i] > 0 && now >= self.off_at[i] {
                self.fire(shared, i, None);
            }
        }
        // tempo: the DAW's beat position while it plays, or our own clock at a fixed tempo
        let (beats, run) = match fixed_bpm {
            Some(b) => {
                self.beats += dt.min(0.5) * b as f64 / 60.0;
                (self.beats, true)
            }
            None => {
                let hb = f64::from_bits(shared.beat_bits.load(Relaxed));
                let playing = shared.transport_playing.load(Relaxed);
                if hb != self.host_beats {
                    self.host_beats = hb;
                    self.host_moved_ms = now;
                    self.beats = hb;
                } else if playing && now.saturating_sub(self.host_moved_ms) > 250 {
                    // playing, but the position stands still: the host doesn't report it – count
                    // the beats ourselves at the host's tempo
                    self.beats += dt.min(0.5) * bpm(shared, None).unwrap_or(120.0) as f64 / 60.0;
                }
                (self.beats, playing)
            }
        };
        let bpm = bpm(shared, fixed_bpm).unwrap_or(120.0) as f64;
        let num = (shared.time_sig.load(Relaxed) >> 8).clamp(1, 32) as f64;
        for i in 0..self.wires.len() {
            let Source::Tempo(f) = self.wires[i].0.src else { continue };
            if !run {
                if self.on[i] {
                    self.fire(shared, i, None);
                }
                self.pulse[i] = i64::MIN;
                continue;
            }
            let per_beat = if f <= 0.0 { 1.0 / num } else { f as f64 };
            let idx = (beats * per_beat).floor() as i64;
            if idx != self.pulse[i] {
                let first = self.pulse[i] == i64::MIN;
                self.pulse[i] = idx;
                if first {
                    continue; // start on the next full pulse, not in the middle of one
                }
                // momentary: half the pulse long; one-shot / latch: as set
                let half_ms = (60_000.0 / bpm / per_beat / 2.0).max(10.0) as u64;
                match self.wires[i].0.mode {
                    HitMode::Momentary => {
                        self.fire(shared, i, Some(1.0));
                        self.off_at[i] = now + half_ms;
                    }
                    _ => self.trigger(shared, i, Some(1.0), now),
                }
            }
        }
    }

    /// Notes per wire, for the window (patch badges)
    pub fn is_empty(&self) -> bool {
        self.wires.is_empty()
    }
}

/// Automation slots → the (buffer, slot) pairs they drive in this patch, and whether they scale
/// (group / device dimmer, like a DCA) or set the value (one channel)
pub fn slot_map(show: &Show, shared: &Shared) -> Vec<(usize, bool, Vec<(usize, usize)>)> {
    use crate::config::SlotTarget;
    let buf_of = |u: u16| (0..crate::shared::MAX_BUFS).find(|&b| shared.buf_active[b].load(Relaxed) && shared.buf_universe[b].load(Relaxed) == u);
    let mut out = Vec::new();
    for (&n, sl) in &show.inputs.slots {
        if n == 0 || n > show.inputs.slot_count {
            continue;
        }
        let mut v: Vec<(usize, usize)> = Vec::new();
        let mut bright = |f: &crate::config::PatchedFixture, v: &mut Vec<(usize, usize)>| {
            if let Some(b) = buf_of(f.universe) {
                for c in 0..f.channels.len() {
                    if f.master_affects(c) && f.slot(c) < DMX_SIZE {
                        v.push((b, f.slot(c)));
                    }
                }
            }
        };
        match &sl.target {
            SlotTarget::None => {}
            SlotTarget::Group(g) => show.fixtures.iter().filter(|f| &f.group == g).for_each(|f| bright(f, &mut v)),
            SlotTarget::Device(d) => show.fixtures.iter().filter(|f| &f.name == d).for_each(|f| bright(f, &mut v)),
            SlotTarget::Channel(d, c) => {
                for f in show.fixtures.iter().filter(|f| &f.name == d) {
                    if let Some(b) = buf_of(f.universe) {
                        if (*c as usize) < f.channels.len() && f.slot(*c as usize) < DMX_SIZE {
                            v.push((b, f.slot(*c as usize)));
                        }
                    }
                }
            }
        }
        if !v.is_empty() {
            let scale = matches!(sl.target, SlotTarget::Group(_) | SlotTarget::Device(_));
            out.push(((n - 1) as usize, scale, v));
        }
    }
    out
}

// ---------------------------------------------------------------------------
// MIDI devices (midir)
// ---------------------------------------------------------------------------

/// Names of the MIDI inputs of this computer (for the list in the window)
pub fn midi_device_names() -> Result<Vec<String>, String> {
    let mi = midir::MidiInput::new("MIDI2DMX scan").map_err(|e| e.to_string())?;
    Ok(mi.ports().iter().filter_map(|p| mi.port_name(p).ok()).collect())
}

/// Notes from MIDI devices, from midir's thread to the sender thread
pub type DevQueue = Mutex<VecDeque<(String, u8, u8, f32)>>;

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
                let name = w.clone();
                mi.connect(&port, "MIDI2DMX in", move |_, msg, _| midi_bytes(&sh, &name, msg), ())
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

/// Raw MIDI bytes from a device → queue for the router (only routed notes act)
fn midi_bytes(shared: &Shared, device: &str, msg: &[u8]) {
    let Some(&st) = msg.first() else { return };
    let ch = st & 0x0F;
    let d1 = msg.get(1).copied().unwrap_or(0) & 0x7F;
    let d2 = msg.get(2).copied().unwrap_or(0) & 0x7F;
    let vel = match st & 0xF0 {
        0x90 => d2 as f32 / 127.0,
        0x80 => 0.0,
        _ => return,
    };
    if let Ok(mut q) = shared.dev_queue.lock() {
        if q.len() < 1024 {
            q.push_back((device.to_string(), ch, d1, vel));
        }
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

/// Status line of the local trigger port / OSC device for the window
pub fn set_osc_status(shared: &Shared, trigger: String, device: String) {
    set_status(&shared.osc_status, trigger);
    set_status(&shared.osc_dev_status, device);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn osc_roundtrip() {
        let m = osc_msg("/midi2dmx/hit", &[OscArg::S("a1".into()), OscArg::S("Kick".into()), OscArg::I(1), OscArg::F(0.5)]);
        let mut v = Vec::new();
        parse_osc(&m, &mut v);
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].0, "/midi2dmx/hit");
        assert_eq!(v[0].1[1], OscArg::S("Kick".into()));
        assert_eq!(v[0].1[3], OscArg::F(0.5));
    }

    #[test]
    fn instance_cfg_roundtrip() {
        let c = InstanceCfg { trigger: true, id: "abc123".into(), name: "Snare".into(), audio: true, on_db: -18.0, off_db: -30.0, hold_ms: 60.0 };
        assert_eq!(InstanceCfg::parse(&c.to_text()), c);
        // an empty config gets an ID
        assert!(!InstanceCfg::parse("").id.is_empty());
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
    fn audio_trigger_hysteresis() {
        let live = Live::default();
        live.set(&InstanceCfg { audio: true, on_db: -20.0, off_db: -40.0, hold_ms: 10.0, ..Default::default() });
        let mut a = AudioTrigger::default();
        a.set_sample_rate(1000.0);
        let mut out = [None, None];
        a.process(&live, std::iter::repeat(0.0).take(100), &mut out);
        assert!(out.iter().all(Option::is_none));
        // loud: on
        a.process(&live, std::iter::repeat(0.8).take(20), &mut out);
        assert!(matches!(out[0], Some(Hit::On(_))));
        // between the thresholds (-30 dB): stays on, no new event
        a.process(&live, std::iter::repeat(0.03).take(200), &mut out);
        assert!(out.iter().all(Option::is_none));
        // silence: off
        a.process(&live, std::iter::repeat(0.0).take(500), &mut out);
        assert_eq!(out[0], Some(Hit::Off));
        assert_eq!(live.hits.load(Relaxed), 1);
    }

    #[test]
    fn slot_text_roundtrip() {
        use crate::config::{Slot, SlotTarget};
        for sl in [
            Slot { name: "Warp Pan".into(), target: SlotTarget::Channel("Warp M 1".into(), 5) },
            Slot { name: "Front".into(), target: SlotTarget::Group("Stage Front".into()) },
            Slot { name: String::new(), target: SlotTarget::Device("PAR 2".into()) },
            Slot { name: "leer".into(), target: SlotTarget::None },
        ] {
            assert!(!sl.to_text().contains('#'));
            assert_eq!(Slot::parse(&sl.to_text()), sl);
        }
    }

    #[test]
    fn wire_text_roundtrip() {
        for txt in [
            "trigger:ab12cd:Kick -> gruppe:Stage Front | momentary | dynamisch",
            "audio -> gerät:PAR 1 | oneshot:120 | 80%",
            "tempo:2 -> note:1:40 | latch | 100%",
            "takt -> gruppe:Blinder | momentary | dynamisch",
            "midinote:10:36:nanoPAD -> midi | momentary | dynamisch",
            "midi:nanoKEY2 -> gruppe:Front | latch | 100%",
            "osc -> midi | momentary | dynamisch",
            "osc:1:60 -> gerät:PAR 1 | momentary | dynamisch",
        ] {
            let w = Wire::parse(txt).unwrap();
            let back = w.to_text();
            // nothing in the text may start a comment in config.txt
            assert!(!back.contains('#'), "{back}");
            assert_eq!(Wire::parse(&back).unwrap(), w, "{txt}");
        }
    }
}
