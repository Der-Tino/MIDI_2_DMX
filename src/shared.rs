//! Lock-freier Zustand zwischen Audio-Thread (MIDI rein), Art-Net-Thread
//! (Senden + Konfig neu laden) und GUI.
//!
//! Der Audio-Thread schreibt nur Atomics – keine Locks, keine Allokationen.

use std::sync::atomic::{
    AtomicBool, AtomicI32, AtomicU16, AtomicU32, AtomicU64, AtomicU8, Ordering::Relaxed,
};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, RwLock};

use crate::config::{InputRoute, LinkSrc, MergeMode, Show, BLOCK_SIZE, DMX_SIZE};

/// Source of a linked slot, resolved to buffers
#[derive(Clone, Copy, Debug)]
enum Src {
    Slot(usize, usize),
    Group(usize),
}

/// Maximal 16 verschiedene Universen (= 16 MIDI-Kanäle).
pub const MAX_BUFS: usize = 16;

pub const EV_NOTE_ON: u32 = 1;
pub const EV_NOTE_OFF: u32 = 2;
pub const EV_PRESSURE: u32 = 3;
pub const EV_RELEASE: u32 = 5;

type Row<T> = [T; DMX_SIZE];

const TEST_NONE: u16 = u16::MAX;

/// Milliseconds since the plugin was loaded (for the test timeout)
fn now_ms() -> u64 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed().as_millis() as u64
}

fn row<T>(f: impl Fn() -> T) -> Row<T> {
    std::array::from_fn(|_| f())
}

pub struct Shared {
    /// aktueller Rohwert pro Slot (vor Master)
    pub values: [Row<AtomicU8>; MAX_BUFS],
    /// Wert ohne aktive Note
    pub rest: [Row<AtomicU8>; MAX_BUFS],
    /// wirkt Master/Blackout auf diesen Slot?
    pub intensity: [Row<AtomicBool>; MAX_BUFS],
    pub buf_universe: [AtomicU16; MAX_BUFS],
    pub buf_active: [AtomicBool; MAX_BUFS],
    /// pro MIDI-Kanal: -1 = aus, sonst (Puffer << 2) | Block
    pub midi_map: [AtomicI32; 16],
    /// own notes from the patch, per MIDI channel and note: 0 = as the mapping says,
    /// 1 = drives nothing (its slot got another note), else 2 + (buffer << 9 | slot)
    note_remap: [[AtomicU32; BLOCK_SIZE]; 16],
    /// poly aftertouch changes a held note (fades on one note); off = ignored
    pub aftertouch_enabled: AtomicBool,

    /// MIDI channel for groups (-1 = off) and one value per group (= note)
    pub group_ch: AtomicI32,
    pub group_vals: [AtomicU8; BLOCK_SIZE],
    /// slot has linked sources (shared channels, groups) → highest value wins
    has_link: [Row<AtomicBool>; MAX_BUFS],
    links: RwLock<HashMap<(usize, usize), Vec<Src>>>,

    /// test button: per slot a fixed value (TEST_NONE = no test), overrides MIDI, master and blackout
    test: [Row<AtomicU16>; MAX_BUFS],
    test_on: AtomicBool,
    /// fader override per slot (TEST_NONE = none): wins over MIDI until the next MIDI event on
    /// the slot – unless locked; reset in the fader section
    ovr: [Row<AtomicU16>; MAX_BUFS],
    ovr_lock: [Row<AtomicBool>; MAX_BUFS],
    /// a group note came in → the sender clears unlocked overrides on linked slots
    group_touched: AtomicBool,
    /// the GUI renews this while the button is held; if the GUI goes away the test ends by itself
    test_deadline_ms: AtomicU64,

    pub reload_request: AtomicBool,
    pub packets_sent: AtomicU64,
    pub send_errors: AtomicU64,
    /// (Art << 24) | (Kanal << 16) | (Note << 8) | Wert
    pub last_event: AtomicU32,
    pub event_count: AtomicU32,

    /// nur GUI / Art-Net-Thread, nie Audio-Thread
    pub show: Mutex<Option<Arc<Show>>>,
    pub net_error: Mutex<Option<String>>,

    /// Node-Suche (ArtPoll)
    pub nodes: Mutex<Vec<crate::artnet::NodeInfo>>,
    pub discovery_status: Mutex<String>,
    pub discovery_running: AtomicBool,

    /// the config folder / patch could not be read on the last reload: the previous show keeps running
    pub stale_config: AtomicBool,
    /// Output / Blackout / Master as they are in effect. The window writes them directly (so a
    /// click works even while the host lets the plugin sleep and doesn't apply parameter changes);
    /// host automation comes in through process(). The sender reads these, not the parameters.
    pub out_on: AtomicBool,
    /// the plugin is bypassed in the host: nothing is sent
    pub bypassed: AtomicBool,
    pub blackout_on: AtomicBool,
    pub master_bits: AtomicU32,
    /// how often the sender thread had to be restarted after a crash (0 = never)
    pub sender_restarts: AtomicU32,

    /// status of the USB DMX outputs (written by the sender thread)
    pub usb_status: Mutex<Vec<crate::usb::UsbStatus>>,

    /// REAPER API (only when running as CLAP inside REAPER)
    pub reaper: std::sync::OnceLock<crate::reaper::Reaper>,

    // ---- instance (main / trigger) and audio trigger ----
    pub inst: crate::inputs::Live,
    /// the same as text-able struct, for the window
    pub inst_cfg: Mutex<crate::inputs::InstanceCfg>,
    /// trigger instance: events for the main instance (audio thread → sender thread)
    pub ring: crate::inputs::Ring,

    // ---- tempo from the host ----
    pub tempo_bits: AtomicU32,
    /// numerator << 8 | denominator, 0 = unknown
    pub time_sig: AtomicU32,
    pub beat_bits: AtomicU64,
    pub transport_playing: AtomicBool,

    // ---- inputs ----
    /// DMX from an input route per slot (TEST_NONE = nothing), when it came, and its rule
    inp: [Row<AtomicU16>; MAX_BUFS],
    inp_ms: [AtomicU64; MAX_BUFS],
    inp_mode: [AtomicU8; MAX_BUFS],
    /// slot belongs to a patched fixture (pass-through leaves those alone)
    patched: [Row<AtomicBool>; MAX_BUFS],
    /// buffer only exists for an input route (no MIDI channel): sent only while input arrives
    pub buf_input_only: [AtomicBool; MAX_BUFS],
    pub routes: RwLock<Vec<InputRoute>>,
    pub has_routes: AtomicBool,
    /// DAW automation of "Master" is switched on in Inputs
    pub master_auto: AtomicBool,
    /// Expert mode: routing, fixed tempo and external input act only there
    pub expert: AtomicBool,
    /// the DAW moved "Master" while that is switched off (hint in the window)
    pub master_ignored: AtomicBool,
    /// automation slots that moved since loading (only those act)
    pub slot_moved: Vec<AtomicBool>,
    /// group / device dimmers below 100 %: (slot label, ‰) – shown in Live and the troubleshooting
    pub dca_info: Mutex<Vec<(String, u16)>>,
    /// local trigger port / OSC input device: status lines for the window
    pub osc_status: Mutex<String>,
    pub osc_dev_status: Mutex<String>,
    /// notes from MIDI devices on their way to the router
    pub dev_queue: crate::inputs::DevQueue,
    /// (wanted name, open?, status text)
    pub midi_dev_status: Mutex<Vec<(String, bool, String)>>,
    /// trigger instances / OSC senders seen by this main instance
    pub sources_seen: Mutex<Vec<crate::inputs::SourceSeen>>,
    /// automation slots: the DAW's value 0–255 (SLOT_UNSET = not seen yet), audio thread → sender
    pub slot_vals: Vec<AtomicU16>,
    /// group / device dimmer from automation slots: a factor per slot in ‰ (1000 = untouched),
    /// on brightness channels only – like a DCA, the notes keep working underneath
    dca: [Row<AtomicU16>; MAX_BUFS],
}

pub const SLOT_UNSET: u16 = 0xFFFF;

/// An input that stays quiet this long no longer counts
pub const INPUT_TIMEOUT_MS: u64 = 3000;

impl Default for Shared {
    fn default() -> Self {
        Self {
            values: std::array::from_fn(|_| row(|| AtomicU8::new(0))),
            rest: std::array::from_fn(|_| row(|| AtomicU8::new(0))),
            intensity: std::array::from_fn(|_| row(|| AtomicBool::new(false))),
            buf_universe: std::array::from_fn(|_| AtomicU16::new(0)),
            buf_active: std::array::from_fn(|_| AtomicBool::new(false)),
            midi_map: std::array::from_fn(|_| AtomicI32::new(-1)),
            note_remap: std::array::from_fn(|_| std::array::from_fn(|_| AtomicU32::new(0))),
            aftertouch_enabled: AtomicBool::new(true),
            group_ch: AtomicI32::new(-1),
            group_vals: std::array::from_fn(|_| AtomicU8::new(0)),
            has_link: std::array::from_fn(|_| row(|| AtomicBool::new(false))),
            links: RwLock::new(HashMap::new()),
            test: std::array::from_fn(|_| row(|| AtomicU16::new(TEST_NONE))),
            test_on: AtomicBool::new(false),
            ovr: std::array::from_fn(|_| row(|| AtomicU16::new(TEST_NONE))),
            ovr_lock: std::array::from_fn(|_| row(|| AtomicBool::new(false))),
            group_touched: AtomicBool::new(false),
            test_deadline_ms: AtomicU64::new(0),
            reload_request: AtomicBool::new(true),
            packets_sent: AtomicU64::new(0),
            send_errors: AtomicU64::new(0),
            last_event: AtomicU32::new(0),
            event_count: AtomicU32::new(0),
            show: Mutex::new(None),
            net_error: Mutex::new(None),
            nodes: Mutex::new(Vec::new()),
            discovery_status: Mutex::new(String::new()),
            discovery_running: AtomicBool::new(false),
            stale_config: AtomicBool::new(false),
            out_on: AtomicBool::new(true),
            bypassed: AtomicBool::new(false),
            blackout_on: AtomicBool::new(false),
            master_bits: AtomicU32::new(1.0f32.to_bits()),
            sender_restarts: AtomicU32::new(0),
            usb_status: Mutex::new(Vec::new()),
            reaper: std::sync::OnceLock::new(),
            inst: Default::default(),
            inst_cfg: Mutex::new(Default::default()),
            ring: Default::default(),
            tempo_bits: AtomicU32::new(0),
            time_sig: AtomicU32::new(0),
            beat_bits: AtomicU64::new(0),
            transport_playing: AtomicBool::new(false),
            inp: std::array::from_fn(|_| row(|| AtomicU16::new(TEST_NONE))),
            inp_ms: std::array::from_fn(|_| AtomicU64::new(0)),
            inp_mode: std::array::from_fn(|_| AtomicU8::new(0)),
            patched: std::array::from_fn(|_| row(|| AtomicBool::new(false))),
            buf_input_only: std::array::from_fn(|_| AtomicBool::new(false)),
            routes: RwLock::new(Vec::new()),
            has_routes: AtomicBool::new(false),
            master_auto: AtomicBool::new(false),
            expert: AtomicBool::new(false),
            master_ignored: AtomicBool::new(false),
            slot_moved: (0..crate::config::MAX_SLOTS).map(|_| AtomicBool::new(false)).collect(),
            dca_info: Mutex::new(Vec::new()),
            osc_status: Mutex::new(String::new()),
            osc_dev_status: Mutex::new(String::new()),
            dev_queue: Mutex::new(std::collections::VecDeque::new()),
            midi_dev_status: Mutex::new(Vec::new()),
            sources_seen: Mutex::new(Vec::new()),
            slot_vals: (0..crate::config::MAX_SLOTS).map(|_| AtomicU16::new(SLOT_UNSET)).collect(),
            dca: std::array::from_fn(|_| row(|| AtomicU16::new(1000))),
        }
    }
}

#[inline]
pub fn to_dmx(x: f32) -> u8 {
    (x.clamp(0.0, 1.0) * 255.0 + 0.5) as u8
}

impl Shared {
    /// is anything sent at all: Output on and not bypassed
    pub fn sending(&self) -> bool {
        self.out_on.load(Relaxed) && !self.bypassed.load(Relaxed)
    }

    pub fn master(&self) -> f32 {
        f32::from_bits(self.master_bits.load(Relaxed)).clamp(0.0, 1.0)
    }

    pub fn set_master(&self, v: f32) {
        self.master_bits.store(v.clamp(0.0, 1.0).to_bits(), Relaxed);
    }

    /// master as it goes out: 0 in blackout
    pub fn effective_master(&self) -> f32 {
        if self.blackout_on.load(Relaxed) {
            0.0
        } else {
            self.master()
        }
    }

    // ---------------- Audio-Thread ----------------

    #[inline]
    fn slot(&self, ch: u8, n: u8) -> Option<(usize, usize)> {
        if n as usize >= BLOCK_SIZE {
            return None;
        }
        match self.note_remap[(ch & 0x0F) as usize][n as usize].load(Relaxed) {
            0 => {}
            1 => return None,
            r => {
                let v = (r - 2) as usize;
                let (buf, slot) = (v >> 9, v & 511);
                return (buf < MAX_BUFS).then_some((buf, slot));
            }
        }
        let m = self.midi_map[(ch & 0x0F) as usize].load(Relaxed);
        if m < 0 {
            return None;
        }
        let buf = (m >> 2) as usize;
        let block = (m & 3) as usize;
        (buf < MAX_BUFS).then_some((buf, block * BLOCK_SIZE + n as usize))
    }

    #[inline]
    fn group(&self, ch: u8, n: u8) -> Option<usize> {
        let g = self.group_ch.load(Relaxed);
        (g >= 0 && g as u8 == (ch & 0x0F) && (n as usize) < BLOCK_SIZE).then_some(n as usize)
    }

    /// a MIDI event on a slot ends its (unlocked) fader override
    #[inline]
    fn midi_touch(&self, b: usize, a: usize) {
        if !self.ovr_lock[b][a].load(Relaxed) {
            self.ovr[b][a].store(TEST_NONE, Relaxed);
        }
    }

    #[inline]
    fn set(&self, ch: u8, n: u8, v: u8) {
        if let Some(g) = self.group(ch, n) {
            self.group_vals[g].store(v, Relaxed);
            self.group_touched.store(true, Relaxed);
            return;
        }
        if let Some((b, a)) = self.slot(ch, n) {
            self.values[b][a].store(v, Relaxed);
            self.midi_touch(b, a);
        }
    }

    #[inline]
    fn log(&self, kind: u32, ch: u8, n: u8, v: u8) {
        self.last_event.store(
            (kind << 24) | ((ch as u32 & 0x0F) << 16) | ((n as u32) << 8) | v as u32,
            Relaxed,
        );
        self.event_count.fetch_add(1, Relaxed);
    }

    /// Group / device dimmer factors: all back to 100 %, then these (buffer, slot, ‰) applied
    /// (several on one channel multiply)
    pub fn set_dca(&self, reset: &[(usize, usize)], factors: &[(usize, usize, u16)]) {
        for &(b, a) in reset {
            if b < MAX_BUFS && a < DMX_SIZE {
                self.dca[b][a].store(1000, Relaxed);
            }
        }
        for &(b, a, f) in factors {
            if b < MAX_BUFS && a < DMX_SIZE {
                let cur = self.dca[b][a].load(Relaxed) as u32;
                self.dca[b][a].store((cur * f.min(1000) as u32 / 1000) as u16, Relaxed);
            }
        }
    }

    /// A value from an automation slot: like a note, it ends a fader override
    pub fn set_value(&self, b: usize, a: usize, v: u8) {
        if b < MAX_BUFS && a < DMX_SIZE {
            self.values[b][a].store(v, Relaxed);
            self.midi_touch(b, a);
        }
    }

    /// Velocity 1–127 → DMX 2–255
    pub fn note_on(&self, ch: u8, n: u8, velocity: f32) {
        if velocity <= 0.0 {
            return self.note_off(ch, n);
        }
        let v = to_dmx(velocity);
        self.set(ch, n, v);
        self.log(EV_NOTE_ON, ch, n, v);
    }

    /// Note-Off → Ruhewert aus der Fixture-Datei
    pub fn note_off(&self, ch: u8, n: u8) {
        let mut r = 0;
        if let Some(g) = self.group(ch, n) {
            self.group_vals[g].store(0, Relaxed);
            self.group_touched.store(true, Relaxed);
        } else if let Some((b, a)) = self.slot(ch, n) {
            r = self.rest[b][a].load(Relaxed);
            self.values[b][a].store(r, Relaxed);
            self.midi_touch(b, a);
        }
        self.log(EV_NOTE_OFF, ch, n, r);
    }

    /// Poly-Aftertouch: Wert einer gehaltenen Note live ändern
    pub fn pressure(&self, ch: u8, n: u8, pressure: f32) {
        if !self.aftertouch_enabled.load(Relaxed) {
            return;
        }
        let v = to_dmx(pressure);
        self.set(ch, n, v);
        self.log(EV_PRESSURE, ch, n, v);
    }

    /// CCs carry no values (fades are poly aftertouch); only All Sound Off / All Notes Off
    /// count – REAPER sends them on stop, and every slot goes back to its rest value
    pub fn cc(&self, ch: u8, cc: u8) {
        if cc == 120 || cc == 123 {
            self.release_channel(ch);
        }
    }

    /// alle 128 Slots dieses MIDI-Kanals auf Ruhewert
    pub fn release_channel(&self, ch: u8) {
        if self.group_ch.load(Relaxed) == (ch & 0x0F) as i32 {
            for g in &self.group_vals {
                g.store(0, Relaxed);
            }
            self.group_touched.store(true, Relaxed);
            self.log(EV_RELEASE, ch, 0, 0);
            return;
        }
        // slots this channel drives through own notes
        for n in 0..BLOCK_SIZE as u8 {
            if self.note_remap[(ch & 0x0F) as usize][n as usize].load(Relaxed) >= 2 {
                if let Some((b, a)) = self.slot(ch, n) {
                    self.values[b][a].store(self.rest[b][a].load(Relaxed), Relaxed);
                    self.midi_touch(b, a);
                }
            }
        }
        let m = self.midi_map[(ch & 0x0F) as usize].load(Relaxed);
        if m >= 0 {
            let b = (m >> 2) as usize;
            let start = (m & 3) as usize * BLOCK_SIZE;
            if b < MAX_BUFS {
                for a in start..start + BLOCK_SIZE {
                    self.values[b][a].store(self.rest[b][a].load(Relaxed), Relaxed);
                    self.midi_touch(b, a);
                }
            }
        }
        self.log(EV_RELEASE, ch, 0, 0);
    }

    // ---------------- Art-Net-Thread / GUI ----------------

    /// Wert inkl. verknüpfter Quellen (gemeinsame Kanäle, Gruppen): der höchste gewinnt
    #[inline]
    pub fn effective_raw(&self, b: usize, a: usize) -> u8 {
        let v = self.values[b][a].load(Relaxed);
        if !self.has_link[b][a].load(Relaxed) {
            return v;
        }
        let Ok(links) = self.links.read() else { return v };
        links.get(&(b, a)).map_or(v, |srcs| {
            srcs.iter().fold(v, |acc, s| {
                acc.max(match *s {
                    Src::Slot(b2, a2) => self.values[b2][a2].load(Relaxed),
                    Src::Group(g) => self.group_vals[g].load(Relaxed),
                })
            })
        })
    }

    /// Ausgabewert inkl. Master (0..1) auf Intensitätskanälen
    #[inline]
    pub fn output_value(&self, b: usize, a: usize, master: f32) -> u8 {
        if self.test_on.load(Relaxed) {
            let tv = self.test[b][a].load(Relaxed);
            if tv != TEST_NONE {
                return tv as u8;
            }
        }
        let o = self.ovr[b][a].load(Relaxed);
        let v = if o != TEST_NONE { o as u8 } else { self.effective_raw(b, a) };
        if self.intensity[b][a].load(Relaxed) {
            let dca = self.dca[b][a].load(Relaxed).min(1000) as f32 / 1000.0;
            (v as f32 * master * dca + 0.5) as u8
        } else {
            v
        }
    }

    /// Test button held: these (buffer, slot, value) are sent instead of the show, for ~0.4 s
    /// unless renewed. An empty list ends the test.
    pub fn set_test(&self, slots: &[(usize, usize, u8)]) {
        self.clear_test();
        if slots.is_empty() {
            return;
        }
        for &(b, a, v) in slots {
            if b < MAX_BUFS && a < DMX_SIZE {
                self.test[b][a].store(v as u16, Relaxed);
            }
        }
        self.test_deadline_ms.store(now_ms() + 400, Relaxed);
        self.test_on.store(true, Relaxed);
    }

    pub fn clear_test(&self) {
        if !self.test_on.swap(false, Relaxed) {
            return;
        }
        for row in &self.test {
            for x in row.iter() {
                x.store(TEST_NONE, Relaxed);
            }
        }
    }

    /// Called by the sender: ends a test whose GUI stopped renewing it
    pub fn expire_test(&self) {
        if self.test_on.load(Relaxed) && now_ms() > self.test_deadline_ms.load(Relaxed) {
            self.clear_test();
        }
    }

    pub fn test_active(&self) -> bool {
        self.test_on.load(Relaxed)
    }

    /// Value the fader shows: the override if there is one, else what MIDI set
    pub fn raw_value(&self, b: usize, a: usize) -> u8 {
        let o = self.ovr[b][a].load(Relaxed);
        if o != TEST_NONE {
            o as u8
        } else {
            self.values[b][a].load(Relaxed)
        }
    }

    pub fn has_override(&self, b: usize, a: usize) -> bool {
        self.ovr[b][a].load(Relaxed) != TEST_NONE
    }

    pub fn is_locked(&self, b: usize, a: usize) -> bool {
        self.ovr_lock[b][a].load(Relaxed)
    }

    /// Lock: the override stays even when MIDI arrives. Locking without an override freezes the
    /// current value.
    pub fn set_lock(&self, b: usize, a: usize, on: bool) {
        if b >= MAX_BUFS || a >= DMX_SIZE {
            return;
        }
        if on && !self.has_override(b, a) {
            self.ovr[b][a].store(self.effective_raw(b, a) as u16, Relaxed);
        }
        self.ovr_lock[b][a].store(on, Relaxed);
    }

    /// Reset fader overrides; with `locks` also the locked ones
    pub fn reset_overrides(&self, locks: bool) {
        for b in 0..MAX_BUFS {
            for a in 0..DMX_SIZE {
                if locks {
                    self.ovr_lock[b][a].store(false, Relaxed);
                }
                if !self.ovr_lock[b][a].load(Relaxed) {
                    self.ovr[b][a].store(TEST_NONE, Relaxed);
                }
            }
        }
    }

    /// (any override, any lock) on active buffers – for the GUI
    pub fn override_state(&self) -> (bool, bool) {
        let (mut o, mut l) = (false, false);
        for b in (0..MAX_BUFS).filter(|&b| self.buf_active[b].load(Relaxed)) {
            for a in 0..DMX_SIZE {
                o |= self.ovr[b][a].load(Relaxed) != TEST_NONE;
                l |= self.ovr_lock[b][a].load(Relaxed);
            }
        }
        (o, l)
    }

    /// (overridden but not locked, locked) channel counts on active buffers – for the status lamp
    pub fn override_counts(&self) -> (usize, usize) {
        let (mut o, mut l) = (0, 0);
        for b in (0..MAX_BUFS).filter(|&b| self.buf_active[b].load(Relaxed)) {
            for a in 0..DMX_SIZE {
                if self.ovr_lock[b][a].load(Relaxed) {
                    l += 1;
                } else if self.ovr[b][a].load(Relaxed) != TEST_NONE {
                    o += 1;
                }
            }
        }
        (o, l)
    }

    /// Sender thread: a group note arrived → unlocked overrides on linked slots end
    pub fn clear_group_overrides(&self) {
        if !self.group_touched.swap(false, Relaxed) {
            return;
        }
        for b in 0..MAX_BUFS {
            for a in 0..DMX_SIZE {
                if self.has_link[b][a].load(Relaxed) && !self.ovr_lock[b][a].load(Relaxed) {
                    self.ovr[b][a].store(TEST_NONE, Relaxed);
                }
            }
        }
    }

    /// Fader in der GUI (gilt bis zum nächsten MIDI-Event auf dem Slot)
    pub fn set_manual(&self, b: usize, a: usize, v: u8) {
        if b < MAX_BUFS && a < DMX_SIZE {
            self.ovr[b][a].store(v as u16, Relaxed);
        }
    }

    pub fn reset_all_to_rest(&self) {
        self.reset_overrides(false);
        for b in 0..MAX_BUFS {
            if self.buf_active[b].load(Relaxed) {
                for a in 0..DMX_SIZE {
                    self.values[b][a].store(self.rest[b][a].load(Relaxed), Relaxed);
                }
            }
        }
    }

    pub fn buffer_for_universe(&self, u: u16) -> Option<usize> {
        (0..MAX_BUFS).find(|&b| {
            self.buf_active[b].load(Relaxed) && self.buf_universe[b].load(Relaxed) == u
        })
    }

    /// Neue Konfiguration übernehmen. Alle Slots gehen auf ihren Ruhewert.
    pub fn apply_show(&self, show: &Show) {
        // what is playing right now, per universe: a reload (saving a patch, a fixture, the
        // settings) must not drop the light – slots that stay the same keep value, override and lock
        struct Keep {
            values: Vec<u8>,
            rest: Vec<u8>,
            ovr: Vec<u16>,
            lock: Vec<bool>,
        }
        let mut keep: HashMap<u16, Keep> = HashMap::new();
        for b in 0..MAX_BUFS {
            if self.buf_active[b].load(Relaxed) {
                keep.insert(
                    self.buf_universe[b].load(Relaxed),
                    Keep {
                        values: (0..DMX_SIZE).map(|a| self.values[b][a].load(Relaxed)).collect(),
                        rest: (0..DMX_SIZE).map(|a| self.rest[b][a].load(Relaxed)).collect(),
                        ovr: (0..DMX_SIZE).map(|a| self.ovr[b][a].load(Relaxed)).collect(),
                        lock: (0..DMX_SIZE).map(|a| self.ovr_lock[b][a].load(Relaxed)).collect(),
                    },
                );
            }
        }
        for m in &self.midi_map {
            m.store(-1, Relaxed);
        }

        let mut unis: Vec<u16> = Vec::new();
        for t in show.midi.iter().flatten() {
            if !unis.contains(&t.universe) {
                unis.push(t.universe);
            }
        }
        let midi_unis = unis.len();
        // universes that only an input route fills get a buffer too (sent while input arrives)
        // DMX input only with "Allow external input"
        let routes: &[InputRoute] = if show.inputs.external { &show.inputs.routes } else { &[] };
        for r in routes {
            if !unis.contains(&r.universe) && unis.len() < MAX_BUFS {
                unis.push(r.universe);
            }
        }
        if let Ok(mut g) = self.routes.write() {
            *g = routes.to_vec();
        }
        self.has_routes.store(!routes.is_empty(), Relaxed);

        for b in 0..MAX_BUFS {
            match unis.get(b) {
                Some(&u) => {
                    if self.buf_universe[b].load(Relaxed) != u || !self.buf_active[b].load(Relaxed) {
                        self.inp_ms[b].store(0, Relaxed);
                    }
                    self.buf_universe[b].store(u, Relaxed);
                    self.buf_input_only[b].store(b >= midi_unis, Relaxed);
                    let old = keep.get(&u);
                    for a in 0..DMX_SIZE {
                        self.patched[b][a].store(show.lookup(u, a).is_some(), Relaxed);
                        let (rest, inten) = show.slot_info(u, a);
                        self.rest[b][a].store(rest, Relaxed);
                        self.intensity[b][a].store(inten, Relaxed);
                        // same universe and the slot still has the same resting value (same kind
                        // of channel): keep what is playing; otherwise start from the resting value
                        match old.filter(|k| k.rest[a] == rest) {
                            Some(k) => {
                                self.values[b][a].store(k.values[a], Relaxed);
                                self.ovr[b][a].store(k.ovr[a], Relaxed);
                                self.ovr_lock[b][a].store(k.lock[a], Relaxed);
                            }
                            None => {
                                self.values[b][a].store(rest, Relaxed);
                                self.ovr[b][a].store(TEST_NONE, Relaxed);
                                self.ovr_lock[b][a].store(false, Relaxed);
                            }
                        }
                    }
                    self.buf_active[b].store(true, Relaxed);
                }
                None => self.buf_active[b].store(false, Relaxed),
            }
        }

        for (ch, t) in show.midi.iter().enumerate() {
            if let Some(t) = t {
                if let Some(b) = unis.iter().position(|&u| u == t.universe) {
                    self.midi_map[ch].store(((b as i32) << 2) | t.block as i32, Relaxed);
                }
            }
        }
        self.aftertouch_enabled.store(show.aftertouch_input, Relaxed);

        // own notes from the patch: the note goes to its slot; the slot's usual note drives nothing
        for row in &self.note_remap {
            for x in row {
                x.store(0, Relaxed);
            }
        }
        for (&(u, slot), &(ch, n)) in &show.slot_note {
            if let Some(b) = unis.iter().position(|&x| x == u) {
                if (n as usize) < BLOCK_SIZE && slot < DMX_SIZE {
                    self.note_remap[(ch & 0x0F) as usize][n as usize].store(2 + ((b << 9) | slot) as u32, Relaxed);
                }
            }
            if let Some((dc, dn)) = show.default_midi_for(u, slot) {
                if !show.note_slot.contains_key(&(dc, dn)) && (dn as usize) < BLOCK_SIZE {
                    self.note_remap[(dc & 0x0F) as usize][dn as usize].store(1, Relaxed);
                }
            }
        }

        // groups and shared channels – group levels stay unless the group channel changed
        let has_groups = !show.groups.is_empty();
        let new_gch = match show.group_channel {
            Some(c) if has_groups => c as i32,
            _ => -1,
        };
        if self.group_ch.swap(new_gch, Relaxed) != new_gch {
            for g in &self.group_vals {
                g.store(0, Relaxed);
            }
        }
        let buf_of = |u: u16| unis.iter().position(|&x| x == u);
        let mut map: HashMap<(usize, usize), Vec<Src>> = HashMap::new();
        for (u, a, src) in show.links() {
            let Some(b) = buf_of(u) else { continue };
            let src = match src {
                LinkSrc::Slot(u2, a2) => match buf_of(u2) {
                    Some(b2) => Src::Slot(b2, a2),
                    None => continue,
                },
                LinkSrc::Group(g) => Src::Group(g as usize),
            };
            map.entry((b, a)).or_default().push(src);
        }
        for b in 0..MAX_BUFS {
            for a in 0..DMX_SIZE {
                self.has_link[b][a].store(map.contains_key(&(b, a)), Relaxed);
            }
        }
        if let Ok(mut g) = self.links.write() {
            *g = map;
        }
    }

    /// Values from an input route for our universe `uni`, starting at slot `offset`
    pub fn feed_input(&self, uni: u16, mode: MergeMode, offset: usize, data: &[u8]) {
        let Some(b) = (0..MAX_BUFS).find(|&b| self.buf_active[b].load(Relaxed) && self.buf_universe[b].load(Relaxed) == uni) else {
            return;
        };
        for (i, v) in data.iter().enumerate() {
            if let Some(x) = self.inp[b].get(offset + i) {
                x.store(*v as u16, Relaxed);
            }
        }
        self.inp_mode[b].store(mode as u8, Relaxed);
        self.inp_ms[b].store(crate::inputs::now_ms(), Relaxed);
    }

    /// Is an input arriving on this buffer right now?
    pub fn input_live(&self, b: usize) -> bool {
        let t = self.inp_ms[b].load(Relaxed);
        t > 0 && crate::inputs::now_ms().saturating_sub(t) < INPUT_TIMEOUT_MS
    }

    /// Merge the input of buffer `b` into a computed frame (sender thread)
    pub fn merge_input(&self, b: usize, frame: &mut [u8; DMX_SIZE]) {
        if !self.input_live(b) {
            return;
        }
        let mode = match self.inp_mode[b].load(Relaxed) {
            0 => MergeMode::Htp,
            1 => MergeMode::Input,
            _ => MergeMode::Fill,
        };
        for (a, out) in frame.iter_mut().enumerate() {
            let v = self.inp[b][a].load(Relaxed);
            if v == TEST_NONE {
                continue;
            }
            let v = v as u8;
            match mode {
                MergeMode::Htp => *out = (*out).max(v),
                MergeMode::Input => *out = v,
                MergeMode::Fill => {
                    if !self.patched[b][a].load(Relaxed) {
                        *out = v
                    }
                }
            }
        }
    }

    pub fn is_patched(&self, b: usize, a: usize) -> bool {
        self.patched[b][a].load(Relaxed)
    }

    /// Instance settings: into the atomics for the audio thread and the struct for the window
    pub fn set_instance(&self, c: &crate::inputs::InstanceCfg) {
        self.inst.set(c);
        if let Ok(mut g) = self.inst_cfg.lock() {
            *g = c.clone();
        }
    }

    pub fn instance(&self) -> crate::inputs::InstanceCfg {
        self.inst_cfg.lock().map(|g| g.clone()).unwrap_or_default()
    }

    pub fn set_net_error(&self, e: Option<String>) {
        if let Ok(mut g) = self.net_error.lock() {
            *g = e;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::tests::show_with_patch;

    fn bridge(tag: &str, patch: &str) -> (std::path::PathBuf, Show, Arc<Shared>, usize) {
        let (dir, show) = show_with_patch(tag, patch);
        let sh = Arc::new(Shared::default());
        sh.apply_show(&show);
        let b = sh.buffer_for_universe(0).expect("universe 0 has a buffer");
        (dir, show, sh, b)
    }

    #[test]
    fn tempo_pulse_lights_the_device() {
        let (dir, mut show, sh, b) = bridge("tempo", "PAR | generic_par_rgb | 0 | 1\n");
        show.inputs.wires.push(crate::config::Wire {
            src: crate::config::Source::Tempo(1.0),
            dst: crate::config::Target::Device("PAR".into()),
            mode: crate::config::HitMode::OneShot(5000),
            level: Some(100),
        });
        let mut r = crate::inputs::Router::default();
        r.load(&show, &sh);
        sh.tempo_bits.store(120.0f32.to_bits(), Relaxed);
        sh.transport_playing.store(true, Relaxed);
        // first position: no pulse in the middle of a beat
        sh.beat_bits.store(0.5f64.to_bits(), Relaxed);
        r.tick(&sh, None);
        assert_eq!(sh.raw_value(b, 0), 0);
        // next beat: the device's brightness goes up
        sh.beat_bits.store(1.1f64.to_bits(), Relaxed);
        r.tick(&sh, None);
        assert_eq!(sh.raw_value(b, 0), 255, "tempo pulse reaches the red channel");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn velocity_becomes_dmx_value() {
        assert_eq!(to_dmx(0.0), 0);
        assert_eq!(to_dmx(0.5), 128);
        assert_eq!(to_dmx(1.0), 255);
        assert_eq!(to_dmx(2.0), 255);
        assert_eq!(to_dmx(-1.0), 0);
    }

    #[test]
    fn note_on_off_and_release() {
        let (dir, show, sh, b) = bridge("noteon", "PAR | generic_par_rgb | 0 | 1\n");
        sh.note_on(0, 0, 1.0);
        sh.note_on(0, 1, 0.5);
        assert_eq!(sh.raw_value(b, 0), 255);
        assert_eq!(sh.raw_value(b, 1), 128);
        assert!(sh.event_count.load(Relaxed) >= 2);
        // note off → the channel's rest value from the fixture
        sh.note_off(0, 0);
        assert_eq!(sh.raw_value(b, 0), show.slot_info(0, 0).0);
        // velocity 0 counts as note off
        sh.note_on(0, 1, 0.0);
        assert_eq!(sh.raw_value(b, 1), show.slot_info(0, 1).0);
        // a CC carries no value: CC 2 leaves slot 2 alone
        let before = sh.raw_value(b, 2);
        sh.cc(0, 2);
        assert_eq!(sh.raw_value(b, 2), before);
        // poly aftertouch changes a held note (a fade on one note) …
        sh.note_on(0, 2, 0.5);
        sh.pressure(0, 2, 1.0);
        assert_eq!(sh.raw_value(b, 2), 255);
        // … unless switched off
        sh.aftertouch_enabled.store(false, Relaxed);
        sh.pressure(0, 2, 0.0);
        assert_eq!(sh.raw_value(b, 2), 255);
        sh.aftertouch_enabled.store(true, Relaxed);
        // All Notes Off (CC 123) sends the whole MIDI channel back to rest
        sh.cc(0, 123);
        assert_eq!(sh.raw_value(b, 2), show.slot_info(0, 2).0);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn second_midi_channel_is_the_second_block() {
        let (dir, _show, sh, b) = bridge("block2", "PAR | generic_par_rgb | 0 | 129\n");
        sh.note_on(1, 0, 1.0);
        assert_eq!(sh.raw_value(b, 128), 255);
        assert_eq!(sh.raw_value(b, 0), 0);
        // an unmapped MIDI channel does nothing
        sh.note_on(15, 0, 1.0);
        assert_eq!(sh.raw_value(b, 0), 0);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn custom_note_drives_its_channel_only() {
        let (dir, _show, sh, b) = bridge("custom", "PAR | generic_par_rgb | 0 | 1 | notes=1.1=2:60\n");
        sh.note_on(1, 60, 1.0);
        assert_eq!(sh.raw_value(b, 0), 255);
        sh.note_off(1, 60);
        // the default note of that channel is free now and no longer drives it
        sh.note_on(0, 0, 1.0);
        assert_ne!(sh.raw_value(b, 0), 255);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn master_dims_colour_channels() {
        let (dir, _show, sh, b) = bridge("master", "PAR | generic_par_rgb | 0 | 1\n");
        sh.note_on(0, 0, 1.0);
        assert_eq!(sh.output_value(b, 0, 1.0), 255);
        let half = sh.output_value(b, 0, 0.5);
        assert!((127..=128).contains(&half), "{half}");
        assert_eq!(sh.output_value(b, 0, 0.0), 0);
        sh.set_master(0.25);
        assert!((sh.master() - 0.25).abs() < 1e-6);
        sh.blackout_on.store(true, Relaxed);
        assert_eq!(sh.effective_master(), 0.0);
        let _ = std::fs::remove_dir_all(dir);
    }
}
