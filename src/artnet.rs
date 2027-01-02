//! Art-Net-Sender in eigenem Thread.
//!
//! - sendet jedes aktive Universum mit `refresh_hz` (Keep-Alive)
//! - Änderungen gehen sofort raus, aber nie schneller als ~44 Hz pro Universum
//! - prüft ca. jede Sekunde, ob Konfig-Dateien gespeichert wurden → neu laden
//! - Netzwerkfehler (Kabel gezogen, WLAN weg) → Socket neu aufbauen, weiter

use std::net::{Ipv4Addr, SocketAddrV4, UdpSocket};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::config::{self, DMX_SIZE};
use crate::shared::{Shared, MAX_BUFS};
use crate::tf;
use crate::BridgeParams;

const MIN_INTERVAL: Duration = Duration::from_micros(22_700);
const CHECK_INTERVAL: Duration = Duration::from_millis(750);
const TICK: Duration = Duration::from_millis(2);
const PACKET_LEN: usize = 18 + DMX_SIZE;

pub struct Sender {
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl Sender {
    pub fn start(shared: Arc<Shared>, params: Arc<BridgeParams>) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let stop2 = stop.clone();
        let handle = thread::Builder::new()
            .name("dmx-bridge-artnet".into())
            .spawn(move || {
                // safety net: if anything in the loop ever panics, the output must not just stop –
                // start the loop again (it reloads the show) and count it for the header
                while !stop2.load(Relaxed) {
                    let (sh, pa, st) = (shared.clone(), params.clone(), stop2.clone());
                    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || run(sh, pa, st)));
                    if r.is_ok() {
                        break;
                    }
                    shared.sender_restarts.fetch_add(1, Relaxed);
                    thread::sleep(Duration::from_millis(200));
                }
            })
            .ok();
        Self { stop, handle }
    }
}

impl Drop for Sender {
    fn drop(&mut self) {
        self.stop.store(true, Relaxed);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

/// Konfig-Ordner aus dem Plugin-State, leer = Standardordner
pub fn effective_dir(params: &BridgeParams) -> PathBuf {
    let s = params
        .config_dir
        .read()
        .map(|s| s.trim().to_string())
        .unwrap_or_default();
    // empty, or the old default folder saved in a project: the (moved) default folder
    if s.is_empty() || PathBuf::from(&s) == config::legacy_config_dir() {
        config::default_config_dir()
    } else {
        PathBuf::from(s)
    }
}

/// Aktiver Patch dieser Instanz ("" = patch.txt)
pub fn effective_patch(params: &BridgeParams) -> String {
    params
        .patch_name
        .read()
        .map(|s| config::sanitize_patch_name(&s))
        .unwrap_or_default()
}

fn make_socket() -> std::io::Result<UdpSocket> {
    let s = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))?;
    s.set_broadcast(true)?;
    s.set_nonblocking(true)?;
    // the monitor tells our own packets from other programs on this PC by this port
    if let Ok(a) = s.local_addr() {
        crate::monitor::add_own_port(a.port());
    }
    Ok(s)
}

fn write_header(p: &mut [u8; PACKET_LEN]) {
    p[..8].copy_from_slice(b"Art-Net\0");
    p[8] = 0x00; // OpDmx 0x5000, little endian
    p[9] = 0x50;
    p[10] = 0; // ProtVer 14
    p[11] = 14;
    p[13] = 0; // Physical
    p[16] = (DMX_SIZE >> 8) as u8;
    p[17] = (DMX_SIZE & 0xFF) as u8;
}

fn run(shared: Arc<Shared>, params: Arc<BridgeParams>, stop: Arc<AtomicBool>) {
    let mut packet = [0u8; PACKET_LEN];
    write_header(&mut packet);

    let mut current_dir: Option<PathBuf> = None;
    let mut fp = 0u64;
    let mut last_check: Option<Instant> = None;

    let mut target = SocketAddrV4::new(Ipv4Addr::BROADCAST, 6454);
    let mut refresh = Duration::from_millis(25);

    let mut socket: Option<UdpSocket> = None;
    let mut socket_retry = Instant::now();
    let mut error_shown = false;

    let mut seq: u8 = 0;
    let mut frame = [0u8; DMX_SIZE];
    let mut last_frame = [[0u8; DMX_SIZE]; MAX_BUFS];
    let mut last_time: [Option<Instant>; MAX_BUFS] = [None; MAX_BUFS];

    // outputs per universe (config.txt "ausgang N = …"); USB adapters in their own threads
    let mut outputs: Vec<config::OutputCfg> = Vec::new();
    let mut usb = crate::usb::UsbManager::default();
    let mut usb_status_t = Instant::now();
    // sACN, OSC and OLA (see netout.rs)
    let mut sacn = crate::netout::sacn_header(&crate::netout::new_cid());
    let mut sacn_seq = [0u8; MAX_BUFS];
    let mut osc_last: Vec<Option<[u8; DMX_SIZE]>> = vec![None; MAX_BUFS];
    let mut ola: Option<crate::netout::Ola> = None;
    let mut mon_keep = Instant::now();
    // bypass: blackout for a moment, then silence
    let mut was_bypassed = false;
    let mut black_until: Option<Instant> = None;
    // inputs (main instance) and the hand-over to the main instance (trigger instance)
    let mut trig_in = crate::inputs::OscIn::default();
    let mut osc_dev = crate::inputs::OscIn::default();
    let mut osc_out = crate::inputs::OscOut::default();
    let mut router = crate::inputs::Router::default();
    let mut status_at = Instant::now() - Duration::from_secs(2);
    let mut osc_msgs: Vec<(String, Vec<crate::inputs::OscArg>)> = Vec::new();
    let mut events: Vec<crate::inputs::Event> = Vec::new();
    let mut midi_devs = crate::inputs::MidiDevs::default();
    let mut inputs = config::Inputs::default();
    let mut net_routes = false;
    // strobe channels on tempo: (buffer, slot, factor, strobe ranges)
    let mut tempo_slots: Vec<(usize, usize, f32, Vec<config::Capability>)> = Vec::new();
    // automation slots: (slot index, the (buffer, slot) it drives), last value seen
    let mut auto_map: Vec<(usize, bool, Vec<(usize, usize)>)> = Vec::new();
    let mut auto_seen: Vec<u16> = Vec::new();
    // group / device dimmer slots that have moved (only those scale – a slot at 0 after loading
    // must not make anything dark)
    let mut auto_moved: Vec<bool> = Vec::new();
    // sACN per-channel priority (claim only patched channels), sent once a second
    let mut sacn_per_channel = false;
    let mut sacn_prio = 100u8;
    let mut sacn_dd_time: [Option<Instant>; MAX_BUFS] = [None; MAX_BUFS];
    let mut sacn_dd = crate::netout::sacn_header(&crate::netout::new_cid());

    while !stop.load(Relaxed) {
        let now = Instant::now();

        // ---- Konfiguration (neu) laden ----
        let forced = shared.reload_request.swap(false, Relaxed);
        if forced || last_check.map_or(true, |t| now.duration_since(t) >= CHECK_INTERVAL) {
            last_check = Some(now);
            let dir = effective_dir(&params);
            let patch = effective_patch(&params);
            let new_fp = config::fingerprint(&dir, &patch);
            // folder or patch file not readable right now (USB stick, network or cloud folder
            // syncing): keep the show that is running instead of loading an empty one
            let readable = dir.is_dir()
                && (patch.is_empty() || config::patch_path(&dir, &patch).is_file());
            let have_show = current_dir.is_some();
            shared.stale_config.store(have_show && !readable, Relaxed);
            if (forced || current_dir.as_ref() != Some(&dir) || new_fp != fp) && (readable || !have_show) {
                let mut show = config::load_show(&dir, &patch);
                // Simple mode: no routing, no fixed tempo, no external input – in effect only for
                // the sender; the show the window edits and saves keeps everything
                let all_inputs = show.inputs.clone();
                if !shared.expert.load(Relaxed) {
                    show.inputs.external = false;
                    show.inputs.wires.clear();
                    show.inputs.fixed_bpm = None;
                }
                crate::monitor::set_background(config::read_ui_prefs(&dir).monitor_background);
                fp = config::fingerprint(&dir, &patch);
                target = SocketAddrV4::new(show.artnet_ip, show.artnet_port);
                refresh = Duration::from_secs_f32(1.0 / show.refresh_hz);
                outputs = show.outputs.clone();
                crate::usb::set_open_dmx_hz(show.open_dmx_hz);
                sacn[108] = show.sacn_priority;
                let wanted: Vec<config::OutKind> = outputs.iter().map(|o| o.kind.clone()).collect();
                usb.reconcile(&wanted);
                // OLA only runs while an output uses it
                if wanted.contains(&config::OutKind::Ola) {
                    ola.get_or_insert_with(crate::netout::Ola::start);
                } else {
                    ola = None;
                }
                osc_last = vec![None; MAX_BUFS];
                shared.apply_show(&show);
                inputs = show.inputs.clone();
                shared.master_auto.store(inputs.master_auto, Relaxed);
                net_routes = inputs.external && inputs.routes.iter().any(|r| r.proto != config::InProto::Osc);
                router.load(&show, &shared);
                // old dimmer factors off before the new map
                let old: Vec<(usize, usize)> = auto_map.iter().filter(|x| x.1).flat_map(|x| x.2.iter().copied()).collect();
                shared.set_dca(&old, &[]);
                auto_map = crate::inputs::slot_map(&show, &shared);
                // the first value seen after loading does not write: a slot acts once it moves
                auto_seen = auto_map.iter().map(|(i, _, _)| shared.slot_vals.get(*i).map_or(crate::shared::SLOT_UNSET, |c| c.load(Relaxed))).collect();
                auto_moved = vec![false; auto_map.len()];
                for m in &shared.slot_moved {
                    m.store(false, Relaxed);
                }
                if let Ok(mut g) = shared.dca_info.lock() {
                    g.clear();
                }
                sacn_per_channel = show.sacn_per_channel;
                sacn_prio = show.sacn_priority;
                // the same CID for data and priority packets: receivers pair them per source
                sacn_dd = sacn;
                tempo_slots.clear();
                for fx in &show.fixtures {
                    let Some(b) = (0..MAX_BUFS).find(|&b| shared.buf_active[b].load(Relaxed) && shared.buf_universe[b].load(Relaxed) == fx.universe) else { continue };
                    for &(c, f) in &fx.tempo {
                        let Some(ch) = fx.channels.get(c) else { continue };
                        let caps = if ch.caps.iter().any(|x| matches!(x.effect, config::Effect::Strobe { .. })) {
                            ch.caps.clone()
                        } else {
                            config::default_shutter_caps()
                        };
                        let a = fx.slot(c);
                        if a < DMX_SIZE {
                            tempo_slots.push((b, a, f, caps));
                        }
                    }
                }
                show.inputs = all_inputs;
                if let Ok(mut g) = shared.show.lock() {
                    *g = Some(Arc::new(show));
                }
                current_dir = Some(dir);
                last_time = [None; MAX_BUFS];
            }
        }

        // ---- Socket ----
        if socket.is_none() && now >= socket_retry {
            match make_socket() {
                Ok(s) => socket = Some(s),
                Err(e) => {
                    shared.set_net_error(Some(format!("Socket: {e}")));
                    error_shown = true;
                    socket_retry = now + Duration::from_secs(2);
                }
            }
        }

        // ---- Eingänge / trigger instance ----
        let trigger_mode = shared.inst.trigger.load(Relaxed);
        if trigger_mode {
            // a trigger instance sends no DMX: its hits go to the main instance on this computer
            trig_in.reconcile(None);
            osc_dev.reconcile(None);
            midi_devs.close_all(&shared);
            osc_out.drain(&shared, inputs.trigger_port);
        } else {
            use std::net::Ipv4Addr;
            // local trigger port: always open on 127.0.0.1 (nothing from the network)
            let te = trig_in.reconcile(Some((Ipv4Addr::LOCALHOST, inputs.trigger_port)));
            let want_dev = inputs.osc.filter(|_| inputs.external).map(|p| (Ipv4Addr::UNSPECIFIED, p));
            let de = osc_dev.reconcile(want_dev);
            if te.is_some() || de.is_some() || now.duration_since(status_at) >= Duration::from_secs(1) {
                status_at = now;
                let tp = inputs.trigger_port;
                let tstat = match (te, trig_in.is_open()) {
                    (Some(e), _) => tf!("⚠ Port {tp} belegt ({e}) – läuft schon eine Main Instance?", "⚠ port {tp} in use ({e}) – is another main instance running?"),
                    (None, true) => tf!("bereit auf Port {tp}", "ready on port {tp}"),
                    (None, false) => String::new(),
                };
                let dstat = match (de, want_dev, osc_dev.is_open()) {
                    (Some(e), Some((_, p)), _) => tf!("⚠ Port {p} belegt ({e})", "⚠ port {p} in use ({e})"),
                    (None, Some((_, p)), true) => tf!("hört auf Port {p}", "listening on port {p}"),
                    _ => String::new(),
                };
                crate::inputs::set_osc_status(&shared, tstat, dstat);
            }
            osc_msgs.clear();
            events.clear();
            trig_in.poll(&mut osc_msgs);
            for (a, args) in &osc_msgs {
                crate::inputs::handle_trigger_bus(&shared, a, args, &mut events);
            }
            osc_msgs.clear();
            osc_dev.poll(&mut osc_msgs);
            for (a, args) in &osc_msgs {
                crate::inputs::handle_osc_device(&shared, a, args, &mut events);
            }
            // own audio trigger
            while let Some((kind, _, _, v)) = shared.ring.pop() {
                let on = (kind == crate::inputs::EV_ON).then_some(v as f32 / 127.0);
                events.push(crate::inputs::Event::Hit { id: String::new(), on });
            }
            // MIDI devices
            if let Ok(mut q) = shared.dev_queue.lock() {
                for (d, ch, note, vel) in q.drain(..) {
                    events.push(crate::inputs::Event::Note { device: Some(d), ch, note, vel });
                }
            }
            for ev in &events {
                router.event(&shared, ev);
            }
            router.tick(&shared, inputs.fixed_bpm);
            // automation slots: write on change (the latest change wins against notes)
            let mut dca_changed = false;
            for (k, (i, scale, targets)) in auto_map.iter().enumerate() {
                let v = shared.slot_vals.get(*i).map_or(crate::shared::SLOT_UNSET, |c| c.load(Relaxed));
                if v != auto_seen[k] {
                    if auto_seen[k] != crate::shared::SLOT_UNSET && v != crate::shared::SLOT_UNSET {
                        if let Some(m) = shared.slot_moved.get(*i) {
                            m.store(true, Relaxed);
                        }
                        if *scale {
                            auto_moved[k] = true;
                            dca_changed = true;
                        } else {
                            for &(b, a) in targets {
                                shared.set_value(b, a, v as u8);
                            }
                        }
                    }
                    auto_seen[k] = v;
                }
            }
            // group / device dimmer: factors of all moved slots, several on one channel multiply
            if dca_changed {
                let reset: Vec<(usize, usize)> = auto_map.iter().filter(|x| x.1).flat_map(|x| x.2.iter().copied()).collect();
                let mut f: Vec<(usize, usize, u16)> = Vec::new();
                let mut info: Vec<(String, u16)> = Vec::new();
                for (k, (i, scale, targets)) in auto_map.iter().enumerate() {
                    if *scale && auto_moved[k] && auto_seen[k] != crate::shared::SLOT_UNSET {
                        let permille = (auto_seen[k] as u32 * 1000 / 255) as u16;
                        f.extend(targets.iter().map(|&(b, a)| (b, a, permille)));
                        if permille < 1000 {
                            let n = (*i + 1) as u16;
                            let name = inputs.slots.get(&n).map_or(String::new(), |s| s.name.clone());
                            info.push((config::Slot::display_name(n, &name), permille));
                        }
                    }
                }
                shared.set_dca(&reset, &f);
                if let Ok(mut g) = shared.dca_info.lock() {
                    *g = info;
                }
            }
            if inputs.external {
                midi_devs.reconcile(&shared, &inputs.midi_devices);
            } else {
                midi_devs.close_all(&shared);
            }
            // Art-Net/sACN input routes read through the monitor's listener: keep it running
            if net_routes && now.duration_since(mon_keep).as_secs_f32() >= 1.0 {
                mon_keep = now;
                let _ = crate::monitor::touch();
            }
        }

        // ---- Senden ----
        let mut failed = false;
        // bypass: first ~0.6 s of blackout (all dimmers to 0, so the fixtures go dark instead of
        // holding the last picture in the node), then nothing is sent at all
        let bypassed = shared.bypassed.load(Relaxed);
        if bypassed && !was_bypassed {
            black_until = Some(now + Duration::from_millis(600));
        }
        was_bypassed = bypassed;
        let blacking = bypassed && black_until.is_some_and(|t| now < t);
        let enabled = !trigger_mode && shared.out_on.load(Relaxed) && (!bypassed || blacking);
        usb.set_paused(!enabled);
        if let Some(o) = ola.as_ref() {
            o.set_paused(!enabled);
        }
        shared.expire_test();
        shared.clear_group_overrides();
        // monitor in the background: keep its listener alive (about once a second); costs nothing when off
        let bg_mon = crate::monitor::background();
        if bg_mon && now.duration_since(mon_keep).as_secs_f32() >= 1.0 {
            mon_keep = now;
            let _ = crate::monitor::touch();
        }
        if enabled {
            let master = if blacking { 0.0 } else { shared.effective_master() };

            let bpm = crate::inputs::bpm(&shared, inputs.fixed_bpm);
            for b in 0..MAX_BUFS {
                if !shared.buf_active[b].load(Relaxed) {
                    continue;
                }
                // a universe that only an input route fills: only while input arrives
                if shared.buf_input_only[b].load(Relaxed) && !shared.input_live(b) {
                    continue;
                }
                for (a, out) in frame.iter_mut().enumerate() {
                    *out = shared.output_value(b, a, master);
                }
                // strobe on tempo: while the note is held, the value that flashes at tempo × factor
                if let Some(bpm) = bpm {
                    for (tb, a, f, caps) in tempo_slots.iter().filter(|x| x.0 == b) {
                        let (tb, a) = (*tb, *a);
                        let held = shared.values[tb][a].load(Relaxed);
                        if held > 0 && held != shared.rest[tb][a].load(Relaxed) && !shared.has_override(tb, a) {
                            if let Some(v) = config::strobe_value_for(caps, bpm / 60.0 * f) {
                                frame[a] = v;
                            }
                        }
                    }
                }
                shared.merge_input(b, &mut frame);
                let uni = shared.buf_universe[b].load(Relaxed);
                if bg_mon {
                    crate::monitor::note_internal(uni, &frame);
                }
                let kinds = config::outputs_for(&outputs, uni);

                // USB: hand over the latest frame, the adapter thread does the timing
                for k in kinds.iter().filter(|k| k.is_usb()) {
                    usb.set_frame(k, &frame);
                }
                if let Some(o) = ola.as_ref().filter(|_| kinds.contains(&config::OutKind::Ola)) {
                    o.set_frame(uni, &frame);
                }
                // OSC: only what changed (as QLC+ does), right away
                if let (Some(sock), Some(&dest)) = (
                    socket.as_ref(),
                    kinds.iter().find_map(|k| if let config::OutKind::Osc(a) = k { Some(a) } else { None }),
                ) {
                    let prev = osc_last[b];
                    if prev.as_ref() != Some(&frame) {
                        for (ch, v) in frame.iter().enumerate() {
                            if prev.map_or(true, |p| p[ch] != *v) {
                                let _ = sock.send_to(&crate::netout::osc_dmx(uni, ch, *v), dest);
                            }
                        }
                        osc_last[b] = Some(frame);
                    }
                }

                // Art-Net: keep-alive at the refresh rate, changes right away (max ~44 Hz).
                // "changes only" on all network outputs of this universe: keep-alive once a second
                let net_cfg: Vec<&config::OutputCfg> = outputs
                    .iter()
                    .filter(|o| o.universe == uni && matches!(o.kind, config::OutKind::ArtNet(_) | config::OutKind::Sacn(_)))
                    .collect();
                let keep = if !net_cfg.is_empty() && net_cfg.iter().all(|o| o.changes_only) { Duration::from_secs(1) } else { refresh };
                let due = match last_time[b] {
                    None => true,
                    Some(t) => {
                        let el = now.duration_since(t);
                        el >= keep || (el >= MIN_INTERVAL && frame != last_frame[b])
                    }
                };
                if !due {
                    continue;
                }
                last_frame[b] = frame;
                last_time[b] = Some(now);

                let Some(sock) = socket.as_ref() else { continue };
                let mut sent_any = false;
                // sACN: same timing as Art-Net
                for k in &kinds {
                    let config::OutKind::Sacn(ip) = k else { continue };
                    let su = crate::netout::sacn_universe(uni);
                    let dest = SocketAddrV4::new(ip.unwrap_or(crate::netout::sacn_multicast(su)), crate::netout::SACN_PORT);
                    // per-channel priority: patched channels get ours, the rest 0 = "not ours"
                    if sacn_per_channel && sacn_dd_time[b].map_or(true, |t| now.duration_since(t) >= Duration::from_secs(1)) {
                        sacn_dd_time[b] = Some(now);
                        let mut pr = [0u8; DMX_SIZE];
                        for (a, p) in pr.iter_mut().enumerate() {
                            if shared.is_patched(b, a) {
                                *p = sacn_prio.max(1);
                            }
                        }
                        sacn_seq[b] = sacn_seq[b].wrapping_add(1);
                        crate::netout::sacn_fill(&mut sacn_dd, sacn_seq[b], su, &pr);
                        sacn_dd[125] = 0xDD;
                        let _ = sock.send_to(&sacn_dd, dest);
                    }
                    sacn_seq[b] = sacn_seq[b].wrapping_add(1);
                    crate::netout::sacn_fill(&mut sacn, sacn_seq[b], su, &frame);
                    match sock.send_to(&sacn, dest) {
                        Ok(_) => {
                            shared.packets_sent.fetch_add(1, Relaxed);
                        }
                        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
                        Err(e) => {
                            shared.send_errors.fetch_add(1, Relaxed);
                            shared.set_net_error(Some(crate::tf!("sACN an {dest}: {e}", "sACN to {dest}: {e}")));
                            error_shown = true;
                        }
                    }
                }
                for k in &kinds {
                    let dest = match k {
                        config::OutKind::ArtNet(None) => target,
                        config::OutKind::ArtNet(Some(ip)) => SocketAddrV4::new(*ip, target.port()),
                        _ => continue,
                    };
                    if !sent_any {
                        seq = if seq == 255 { 1 } else { seq + 1 };
                        packet[12] = seq;
                        packet[14] = (uni & 0xFF) as u8; // SubUni
                        packet[15] = ((uni >> 8) & 0x7F) as u8; // Net
                        packet[18..].copy_from_slice(&frame);
                        sent_any = true;
                    }
                    match sock.send_to(&packet, dest) {
                        Ok(_) => {
                            shared.packets_sent.fetch_add(1, Relaxed);
                            if error_shown {
                                shared.set_net_error(None);
                                error_shown = false;
                            }
                        }
                        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
                        Err(e) => {
                            shared.send_errors.fetch_add(1, Relaxed);
                            shared.set_net_error(Some(crate::tf!("Senden an {dest}: {e}", "Sending to {dest}: {e}")));
                            error_shown = true;
                            failed = true;
                        }
                    }
                }
                if failed {
                    break;
                }
            }
        }
        if now.duration_since(usb_status_t) >= Duration::from_millis(300) {
            usb_status_t = now;
            if let Ok(mut g) = shared.usb_status.lock() {
                *g = usb.statuses();
                if let Some(o) = ola.as_ref() {
                    let (ok, text) = o.status();
                    g.push(crate::usb::UsbStatus {
                        kind: config::OutKind::Ola,
                        level: if ok { crate::usb::UsbLevel::Ok } else { crate::usb::UsbLevel::Error },
                        text,
                    });
                }
            }
        }
        if failed {
            socket = None;
            socket_retry = now + Duration::from_secs(1);
        }

        thread::sleep(TICK);
    }
}

// ---------------------------------------------------------------------------
// Node-Suche (ArtPoll) und lokale IP
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct NodeInfo {
    pub ip: Ipv4Addr,
    pub short_name: String,
    pub long_name: String,
    /// Art-Net universes (15-bit port addresses) the node outputs as DMX
    pub universes: Vec<u16>,
}

/// Über welche eigene IP würde der Rechner `target` erreichen?
/// (Es wird nichts gesendet – das Betriebssystem wählt nur die Route.)
pub fn local_ip_for(target: Ipv4Addr) -> Option<Ipv4Addr> {
    let probe = if target.is_broadcast() || target.is_unspecified() {
        Ipv4Addr::new(8, 8, 8, 8)
    } else {
        target
    };
    let s = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    s.connect((probe, 6454)).ok()?;
    match s.local_addr().ok()?.ip() {
        std::net::IpAddr::V4(ip) if !ip.is_unspecified() => Some(ip),
        _ => None,
    }
}

fn artpoll_packet() -> [u8; 14] {
    let mut p = [0u8; 14];
    p[..8].copy_from_slice(b"Art-Net\0");
    p[8] = 0x00; // OpPoll 0x2000, little endian
    p[9] = 0x20;
    p[11] = 14; // ProtVer
    p
}

fn cstr(b: &[u8]) -> String {
    let end = b.iter().position(|&c| c == 0).unwrap_or(b.len());
    String::from_utf8_lossy(&b[..end]).trim().to_string()
}

pub fn parse_poll_reply(buf: &[u8]) -> Option<NodeInfo> {
    if buf.len() < 108 || &buf[..8] != b"Art-Net\0" || buf[8] != 0x00 || buf[9] != 0x21 {
        return None;
    }
    // output ports: NumPorts (173), PortTypes bit 7 = outputs DMX (174..178), SwOut (190..194);
    // universe = Net (18) << 8 | Sub (19) << 4 | SwOut & 0x0F
    let mut universes = Vec::new();
    if buf.len() >= 194 {
        let net = (buf[18] & 0x7F) as u16;
        let sub = (buf[19] & 0x0F) as u16;
        for i in 0..(buf[173] as usize).min(4) {
            if buf[174 + i] & 0x80 != 0 {
                universes.push(net << 8 | sub << 4 | (buf[190 + i] & 0x0F) as u16);
            }
        }
    }
    Some(NodeInfo {
        ip: Ipv4Addr::new(buf[10], buf[11], buf[12], buf[13]),
        short_name: cstr(&buf[26..44]),
        long_name: cstr(&buf[44..108]),
        universes,
    })
}

/// Sucht ~2,5 s lang nach Art-Net-Nodes; Ergebnis landet in `shared.nodes`.
pub fn start_discovery(shared: Arc<Shared>) {
    if shared.discovery_running.swap(true, Relaxed) {
        return;
    }
    if let Ok(mut n) = shared.nodes.lock() {
        n.clear();
    }
    let started = crate::bg::spawn("dmx-bridge-artpoll", {
        let shared = shared.clone();
        move || {
            let status = match discover(&shared) {
                Ok(0) => crate::i18n::t(
                    "Kein Node geantwortet. Ist der Node an und im selben Netz?",
                    "No node answered. Is the node switched on and in the same network?",
                )
                .to_string(),
                Ok(n) => crate::tf!("{n} Node(s) gefunden.", "{n} node(s) found."),
                Err(e) => crate::tf!("Suche fehlgeschlagen: {e}", "Search failed: {e}"),
            };
            if let Ok(mut s) = shared.discovery_status.lock() {
                *s = status;
            }
            shared.discovery_running.store(false, Relaxed);
        }
    });
    if !started {
        shared.discovery_running.store(false, Relaxed);
    }
}

fn discover(shared: &Shared) -> std::io::Result<usize> {
    // Antworten kommen laut Spezifikation an Port 6454; ist der belegt
    // (z. B. QLC+ offen), mit freiem Port weitermachen.
    let sock = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 6454))
        .or_else(|_| UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)))?;
    sock.set_broadcast(true)?;
    sock.set_read_timeout(Some(Duration::from_millis(200)))?;

    let mut targets = vec![
        Ipv4Addr::BROADCAST,
        Ipv4Addr::new(2, 255, 255, 255),
        Ipv4Addr::new(10, 255, 255, 255),
    ];
    if let Some(ip) = local_ip_for(Ipv4Addr::BROADCAST) {
        let o = ip.octets();
        targets.push(Ipv4Addr::new(o[0], o[1], o[2], 255));
    }
    let poll = artpoll_packet();
    for t in &targets {
        let _ = sock.send_to(&poll, (*t, 6454));
    }

    let own: Vec<Ipv4Addr> = local_ip_for(Ipv4Addr::BROADCAST).into_iter().collect();
    let deadline = Instant::now() + Duration::from_millis(2500);
    let mut buf = [0u8; 1024];
    let mut found = 0;
    while Instant::now() < deadline && !crate::bg::stopping() {
        if let Ok((n, _)) = sock.recv_from(&mut buf) {
            if let Some(node) = parse_poll_reply(&buf[..n]) {
                if own.contains(&node.ip) {
                    continue;
                }
                if let Ok(mut list) = shared.nodes.lock() {
                    // big nodes answer once per group of four ports: gather their universes
                    match list.iter_mut().find(|x| x.ip == node.ip) {
                        Some(x) => {
                            for u in node.universes {
                                if !x.universes.contains(&u) {
                                    x.universes.push(u);
                                }
                            }
                            x.universes.sort_unstable();
                        }
                        None => {
                            list.push(node);
                            found += 1;
                        }
                    }
                }
            }
        }
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn artdmx_header() {
        let mut p = [0u8; PACKET_LEN];
        write_header(&mut p);
        assert_eq!(&p[..8], b"Art-Net\0");
        assert_eq!((p[8], p[9]), (0x00, 0x50), "OpDmx, little endian");
        assert_eq!(p[11], 14, "protocol version");
        assert_eq!(u16::from_be_bytes([p[16], p[17]]) as usize, DMX_SIZE);
        assert_eq!(PACKET_LEN, 18 + 512);
    }

    #[test]
    fn artpoll_and_reply() {
        let p = artpoll_packet();
        assert_eq!(&p[..8], b"Art-Net\0");
        assert_eq!((p[8], p[9]), (0x00, 0x20));
        let mut r = vec![0u8; 239];
        r[..8].copy_from_slice(b"Art-Net\0");
        r[9] = 0x21;
        r[10..14].copy_from_slice(&[192, 168, 1, 50]);
        r[26..30].copy_from_slice(b"Node");
        r[44..52].copy_from_slice(b"DMX Node");
        let n = parse_poll_reply(&r).expect("valid ArtPollReply");
        assert_eq!(n.ip, Ipv4Addr::new(192, 168, 1, 50));
        assert_eq!(n.short_name, "Node");
        assert_eq!(n.long_name, "DMX Node");
        assert!(n.universes.is_empty(), "no ports declared");
        // two DMX outputs on net 0, sub 1: universes 16 and 17; a third port only takes input
        r[19] = 1;
        r[173] = 3;
        r[174] = 0x80;
        r[175] = 0x80;
        r[176] = 0x40;
        r[190] = 0;
        r[191] = 1;
        r[192] = 2;
        assert_eq!(parse_poll_reply(&r).unwrap().universes, vec![16, 17]);
        // too short or another opcode
        assert!(parse_poll_reply(&r[..50]).is_none());
        r[9] = 0x50;
        assert!(parse_poll_reply(&r).is_none());
    }
}
