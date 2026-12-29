//! Network monitor: listens for DMX over IP – Art-Net on UDP 6454 and sACN (E1.31) on UDP 5568
//! (multicast groups of the first 32 universes, plus unicast) – and records every packet per
//! protocol, sender and universe. sACN universes are stored in the plugin's numbering
//! (sACN 1 = universe 0), so the same universe over both protocols lines up.
//!
//! Runs only while the monitor tab is open (plus a few seconds). The port is opened with
//! SO_REUSEADDR so that other Art-Net software on this computer can keep using it. What the
//! computer sees: broadcast packets and packets addressed to this computer – unicast between
//! other devices does not reach it.

use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, UdpSocket};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

use crate::config::DMX_SIZE;
use crate::i18n::t;
use crate::tf;

/// DMX-over-IP protocol of a source
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Proto {
    #[default]
    ArtNet,
    Sacn,
}

impl Proto {
    pub fn label(self) -> &'static str {
        match self {
            Proto::ArtNet => "Art-Net",
            Proto::Sacn => "sACN",
        }
    }
}

/// sACN universes the monitor joins (multicast): plugin universes 0–31 = sACN 1–32
pub const SACN_WATCH: u16 = 32;

/// One sender on one universe
#[derive(Clone)]
pub struct Source {
    pub proto: Proto,
    /// sACN: the source name the sender gives itself ("QLC+", "grandMA3" …); Art-Net: empty
    pub name: String,
    /// sACN priority (0–200, default 100); Art-Net: 0
    pub prio: u8,
    pub ip: Ipv4Addr,
    /// UDP port it sends from: two programs on one PC share the IP, not the port
    pub port: u16,
    /// 15-bit Art-Net port address (net · subnet · universe)
    pub universe: u16,
    pub data: [u8; DMX_SIZE],
    pub len: usize,
    /// memory: channel was above 0 at least once since the list / memory was cleared
    pub seen: [bool; DMX_SIZE],
    pub packets: u64,
    pub last: Instant,
    /// packets per second, updated once a second
    pub rate: f32,
    win_start: Instant,
    win_count: u32,
}

impl Source {
    /// sent something in the last two seconds
    pub fn active(&self) -> bool {
        self.last.elapsed() < Duration::from_secs(2)
    }
}

/// The bridge's own output appears as a source with this address
pub const INTERNAL_IP: Ipv4Addr = Ipv4Addr::UNSPECIFIED;

/// memory for the internal source (per universe)
fn internal_seen() -> &'static Mutex<std::collections::HashMap<u16, [bool; DMX_SIZE]>> {
    static S: OnceLock<Mutex<std::collections::HashMap<u16, [bool; DMX_SIZE]>>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(std::collections::HashMap::new()))
}

/// What this bridge sends on a universe, as a monitor source (works for unicast and USB too)
pub fn internal_source(universe: u16, data: [u8; DMX_SIZE]) -> Source {
    let now = Instant::now();
    let mut seen = [false; DMX_SIZE];
    if let Ok(mut m) = internal_seen().lock() {
        let e = m.entry(universe).or_insert([false; DMX_SIZE]);
        for (i, v) in data.iter().enumerate() {
            if *v > 0 {
                e[i] = true;
            }
        }
        seen = *e;
    }
    Source {
        proto: Proto::ArtNet,
        name: String::new(),
        prio: 0,
        ip: INTERNAL_IP,
        port: 0,
        universe,
        data,
        len: DMX_SIZE,
        seen,
        packets: 0,
        last: now,
        rate: 0.0,
        win_start: now,
        win_count: 0,
    }
}

#[derive(Default)]
pub struct Monitor {
    pub sources: Mutex<Vec<Source>>,
    pub error: Mutex<Option<String>>,
    pub local_ips: Mutex<Vec<Ipv4Addr>>,
    running: AtomicBool,
    last_view_ms: AtomicU64,
    /// diagnostics: all UDP packets on 6454 / of them ArtDmx
    pub rx_packets: AtomicU64,
    pub rx_dmx: AtomicU64,
}

fn now_ms() -> u64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_millis() as u64
}

fn global() -> &'static Arc<Monitor> {
    static M: OnceLock<Arc<Monitor>> = OnceLock::new();
    M.get_or_init(|| Arc::new(Monitor::default()))
}

/// "Run in background": keep listening and remembering (MEMORY) while the monitor is not shown.
/// Off by default – a stage laptop should not spend anything on it.
static BACKGROUND: AtomicBool = AtomicBool::new(false);

pub fn set_background(on: bool) {
    BACKGROUND.store(on, Relaxed);
}

pub fn background() -> bool {
    BACKGROUND.load(Relaxed)
}

/// Called by the sender with every frame it computes, only in background mode: remembers which
/// of the bridge's own channels were above 0 (a yes/no per channel, nothing else)
pub fn note_internal(universe: u16, data: &[u8; DMX_SIZE]) {
    if let Ok(mut m) = internal_seen().lock() {
        let e = m.entry(universe).or_insert([false; DMX_SIZE]);
        for (s, v) in e.iter_mut().zip(data.iter()) {
            *s |= *v > 0;
        }
    }
}

/// Call every frame while the monitor is visible: starts the listener if needed
pub fn touch() -> Arc<Monitor> {
    let m = global().clone();
    m.last_view_ms.store(now_ms(), Relaxed);
    if !crate::bg::stopping() && !m.running.swap(true, Relaxed) {
        let m2 = m.clone();
        if !crate::bg::spawn("dmx-bridge-monitor", move || listen(m2)) {
            m.running.store(false, Relaxed);
        }
    }
    m
}

/// Forget which channels were used (memory)
pub fn clear_memory() {
    if let Ok(mut m) = internal_seen().lock() {
        m.clear();
    }
    if let Ok(mut s) = global().sources.lock() {
        for x in s.iter_mut() {
            x.seen = [false; DMX_SIZE];
        }
    }
}

pub fn clear() {
    if let Ok(mut s) = global().sources.lock() {
        s.clear();
    }
}

fn bind() -> Result<UdpSocket, String> {
    use socket2::{Domain, Protocol, Socket, Type};
    let s = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP)).map_err(|e| e.to_string())?;
    let _ = s.set_reuse_address(true);
    let _ = s.set_broadcast(true);
    let addr: SocketAddr = SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, 6454).into();
    s.bind(&addr.into()).map_err(|e| {
        tf!(
            "Port 6454 lässt sich nicht öffnen ({e}) – blockiert ein anderes Programm ihn exklusiv?",
            "Cannot open port 6454 ({e}) – does another program hold it exclusively?"
        )
    })?;
    let u: UdpSocket = s.into();
    u.set_read_timeout(Some(Duration::from_millis(250))).map_err(|e| e.to_string())?;
    Ok(u)
}

fn listen(m: Arc<Monitor>) {
    let sock = match bind() {
        Ok(s) => {
            if let Ok(mut e) = m.error.lock() {
                *e = None;
            }
            s
        }
        Err(e) => {
            if let Ok(mut g) = m.error.lock() {
                *g = Some(e);
            }
            // try again on the next touch after a pause
            crate::bg::sleep(Duration::from_secs(2));
            m.running.store(false, Relaxed);
            return;
        }
    };
    // own addresses, to mark packets from this computer
    let mut own: Vec<Ipv4Addr> = vec![Ipv4Addr::LOCALHOST];
    if let Some(ip) = crate::artnet::local_ip_for(Ipv4Addr::BROADCAST) {
        own.push(ip);
    }
    if let Ok(mut g) = m.local_ips.lock() {
        *g = own;
    }

    // sACN alongside, in its own thread, as long as this listener runs
    let m3 = m.clone();
    crate::bg::spawn("midi2dmx-sacn-monitor", move || listen_sacn(m3));

    let mut buf = [0u8; 1024];
    loop {
        // without "run in background" the listener stops 10 s after the monitor was last shown
        if crate::bg::stopping() || (!background() && now_ms().saturating_sub(m.last_view_ms.load(Relaxed)) > 10_000) {
            break;
        }
        let (n, from) = match sock.recv_from(&mut buf) {
            Ok(x) => x,
            Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {
                tick_rates(&m);
                continue;
            }
            Err(_) => {
                thread::sleep(Duration::from_millis(50));
                continue;
            }
        };
        let SocketAddr::V4(from) = from else { continue };
        m.rx_packets.fetch_add(1, Relaxed);
        if let Some((universe, data)) = parse_dmx(&buf[..n]) {
            m.rx_dmx.fetch_add(1, Relaxed);
            record(&m, Proto::ArtNet, *from.ip(), from.port(), universe, data, "", 0);
        }
        tick_rates(&m);
    }
    m.running.store(false, Relaxed);
}

fn bind_sacn() -> Option<UdpSocket> {
    use socket2::{Domain, Protocol, Socket, Type};
    let s = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP)).ok()?;
    let _ = s.set_reuse_address(true);
    let addr: SocketAddr = SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, crate::netout::SACN_PORT).into();
    s.bind(&addr.into()).ok()?;
    let u: UdpSocket = s.into();
    u.set_read_timeout(Some(Duration::from_millis(250))).ok()?;
    let iface = crate::artnet::local_ip_for(Ipv4Addr::BROADCAST).unwrap_or(Ipv4Addr::UNSPECIFIED);
    for su in 1..=SACN_WATCH {
        let _ = u.join_multicast_v4(&crate::netout::sacn_multicast(su), &iface);
    }
    Some(u)
}

/// sACN listener: runs while the Art-Net listener runs (same on/off rules); without a free
/// port 5568 it just stays quiet – Art-Net keeps working
fn listen_sacn(m: Arc<Monitor>) {
    let Some(sock) = bind_sacn() else { return };
    let mut buf = [0u8; 1200];
    while m.running.load(Relaxed) && !crate::bg::stopping() {
        let (n, from) = match sock.recv_from(&mut buf) {
            Ok(x) => x,
            Err(_) => continue,
        };
        let SocketAddr::V4(from) = from else { continue };
        m.rx_packets.fetch_add(1, Relaxed);
        if let Some(p) = parse_sacn(&buf[..n]) {
            m.rx_dmx.fetch_add(1, Relaxed);
            // in the plugin's numbering: sACN 1 = universe 0
            let uni = p.universe.saturating_sub(1);
            record(&m, Proto::Sacn, *from.ip(), from.port(), uni, p.data, &p.name, p.prio);
        }
    }
}

struct SacnPacket<'a> {
    universe: u16,
    name: String,
    prio: u8,
    data: &'a [u8],
}

/// E1.31 data packet (ANSI E1.31-2016): root vector 4, framing vector 2, DMP start code 0.
/// Preview data and stream-terminated packets are skipped.
fn parse_sacn(p: &[u8]) -> Option<SacnPacket<'_>> {
    if p.len() < 126 || &p[4..16] != b"ASC-E1.17\0\0\0" {
        return None;
    }
    let be32 = |i: usize| u32::from_be_bytes([p[i], p[i + 1], p[i + 2], p[i + 3]]);
    if be32(18) != 0x0000_0004 || be32(40) != 0x0000_0002 || p[117] != 0x02 {
        return None;
    }
    let options = p[112];
    if options & 0x80 != 0 || options & 0x40 != 0 || p[125] != 0 {
        return None;
    }
    let name_raw = &p[44..108];
    let end = name_raw.iter().position(|&b| b == 0).unwrap_or(name_raw.len());
    let name = String::from_utf8_lossy(&name_raw[..end]).trim().to_string();
    let universe = u16::from_be_bytes([p[113], p[114]]);
    let count = (u16::from_be_bytes([p[123], p[124]]) as usize).saturating_sub(1).min(DMX_SIZE);
    let end = (126 + count).min(p.len());
    Some(SacnPacket { universe, name, prio: p[108], data: &p[126..end] })
}

/// ArtDmx (OpCode 0x5000): returns (port address, DMX data)
fn parse_dmx(p: &[u8]) -> Option<(u16, &[u8])> {
    if p.len() < 18 || &p[..8] != b"Art-Net\0" || p[8] != 0x00 || p[9] != 0x50 {
        return None;
    }
    let universe = (p[14] as u16) | ((p[15] as u16 & 0x7F) << 8);
    let len = ((p[16] as usize) << 8 | p[17] as usize).min(DMX_SIZE);
    let end = (18 + len).min(p.len());
    Some((universe, &p[18..end]))
}

#[allow(clippy::too_many_arguments)]
fn record(m: &Monitor, proto: Proto, ip: Ipv4Addr, port: u16, universe: u16, data: &[u8], name: &str, prio: u8) {
    // our own packets can arrive with different sender addresses – Windows hands a broadcast
    // back over loopback (127.0.0.1) now and then, or after a network change. Same port, own
    // address = the same sender: file them under the LAN address, one line, no false conflict.
    let ip = if is_own_port(port) {
        let own = m.local_ips.lock().map(|g| g.clone()).unwrap_or_default();
        if own.contains(&ip) {
            own.iter().copied().find(|a| !a.is_loopback()).unwrap_or(ip)
        } else {
            ip
        }
    } else {
        ip
    };
    // input routes of main instances (never our own packets – that would be a loop)
    let own = is_own_port(port) && is_own(m, ip);
    let inproto = match proto {
        Proto::ArtNet => crate::config::InProto::ArtNet,
        Proto::Sacn => crate::config::InProto::Sacn,
    };
    crate::inputs::feed_network(inproto, own, universe, data);
    let Ok(mut v) = m.sources.lock() else { return };
    let now = Instant::now();
    let s = match v.iter_mut().position(|s| s.proto == proto && s.ip == ip && s.port == port && s.universe == universe) {
        Some(i) => &mut v[i],
        None => {
            v.push(Source {
                proto,
                name: name.to_string(),
                prio,
                ip,
                port,
                universe,
                data: [0; DMX_SIZE],
                len: 0,
                seen: [false; DMX_SIZE],
                packets: 0,
                last: now,
                rate: 0.0,
                win_start: now,
                win_count: 0,
            });
            v.sort_by_key(|s| (s.universe, s.proto as u8, s.ip, s.port));
            let i = v.iter().position(|s| s.proto == proto && s.ip == ip && s.port == port && s.universe == universe).unwrap_or(0);
            &mut v[i]
        }
    };
    if s.name != name {
        s.name = name.to_string();
    }
    s.prio = prio;
    s.data = [0; DMX_SIZE];
    s.data[..data.len()].copy_from_slice(data);
    for (i, v) in data.iter().enumerate() {
        if *v > 0 {
            s.seen[i] = true;
        }
    }
    s.len = data.len();
    s.packets += 1;
    s.last = now;
    s.win_count += 1;
}

fn tick_rates(m: &Monitor) {
    let Ok(mut v) = m.sources.lock() else { return };
    let now = Instant::now();
    for s in v.iter_mut() {
        let el = now.duration_since(s.win_start).as_secs_f32();
        if el >= 1.0 {
            s.rate = s.win_count as f32 / el;
            s.win_count = 0;
            s.win_start = now;
        }
    }
    // forget senders that went quiet a minute ago – in background mode they stay, with their memory
    if !background() {
        v.retain(|s| s.last.elapsed() < Duration::from_secs(60));
    }
}

fn own_ports() -> &'static Mutex<Vec<u16>> {
    static P: OnceLock<Mutex<Vec<u16>>> = OnceLock::new();
    P.get_or_init(|| Mutex::new(Vec::new()))
}

/// A send socket of this plugin (any instance in this host)
pub fn add_own_port(port: u16) {
    if let Ok(mut v) = own_ports().lock() {
        if !v.contains(&port) {
            v.push(port);
        }
    }
}

/// Sent by this plugin (not by another program on the same PC)
pub fn is_own_port(port: u16) -> bool {
    own_ports().lock().map(|v| v.contains(&port)).unwrap_or(false)
}

/// "dieser PC" marker
pub fn is_own(m: &Monitor, ip: Ipv4Addr) -> bool {
    m.local_ips.lock().map(|g| g.contains(&ip)).unwrap_or(false)
}

/// Universe as Net:Sub:Uni plus the plain number
pub fn universe_label(u: u16) -> String {
    u.to_string()
}

/// Net / sub-net / universe of an Art-Net port address – for the tooltip only
pub fn universe_detail(u: u16) -> String {
    tf!(
        "Art-Net-Adresse: Net {} · Sub-Net {} · Universum {} (Port-Adresse {u})",
        "Art-Net address: net {} · sub-net {} · universe {} (port address {u})",
        u >> 8,
        (u >> 4) & 0x0F,
        u & 0x0F
    )
}

/// Status line: packets per second on port 6454. Anything that is not ArtDmx (ArtPoll,
/// ArtPollReply, ArtSync …) is counted apart so it is clear why the numbers can differ.
pub fn listening_text(m: &Monitor, rate: f32, dmx_rate: f32) -> String {
    match m.error.lock().ok().and_then(|g| g.clone()) {
        Some(e) => e,
        None => {
            let other = (rate - dmx_rate).max(0.0);
            let mut t = tf!(
                "lauscht auf UDP 6454 (Art-Net) und 5568 (sACN) · {:.0} DMX-Pakete/s",
                "listening on UDP 6454 (Art-Net) and 5568 (sACN) · {:.0} DMX packets/s",
                dmx_rate
            );
            if other >= 0.5 {
                t.push_str(&tf!(
                    " (+{:.0}/s andere, z. B. ArtPoll)",
                    " (+{:.0}/s other, e.g. ArtPoll)",
                    other
                ));
            }
            t
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_our_own_sacn_packet() {
        let mut p = crate::netout::sacn_header(&[7; 16]);
        let mut frame = [0u8; DMX_SIZE];
        frame[0] = 255;
        frame[12] = 128;
        crate::netout::sacn_fill(&mut p, 1, crate::netout::sacn_universe(3), &frame);
        let s = parse_sacn(&p).expect("valid E1.31 packet");
        assert_eq!(s.universe, 4);
        assert_eq!(s.name, "MIDI2DMX (Der-Tino)");
        assert_eq!(s.prio, 100);
        assert_eq!(s.data.len(), DMX_SIZE);
        assert_eq!((s.data[0], s.data[12]), (255, 128));
        // preview data is not show output
        p[112] |= 0x80;
        assert!(parse_sacn(&p).is_none());
        // an Art-Net packet is not sACN
        assert!(parse_sacn(b"Art-Net\0").is_none());
    }
}
