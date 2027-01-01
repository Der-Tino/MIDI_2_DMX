//! REAPER integration (CLAP only): find the track the plugin sits on and switch on
//! "Prevent anticipative FX" there, and detect whether the plugin is processed live.
//!
//! Background: REAPER renders tracks ahead of time (anticipative FX, 200 ms by default).
//! For audio that is invisible, but this plugin sends Art-Net the moment it is processed,
//! so the light would come early. REAPER's API lets a plugin set the track's performance
//! flags itself (`I_PERFFLAGS`, &2 = no anticipative FX).

use std::ffi::{c_char, c_int, c_void, CStr};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering::Relaxed};

use nih_plug::prelude::ReaperApi;

/// Track performance flag: no anticipative FX
const PERF_NO_ANTICIPATIVE: i32 = 2;

type GetContextFn = unsafe extern "C" fn(host: *const c_void, sel: c_int) -> *mut c_void;
type GetTrackValueFn = unsafe extern "C" fn(track: *mut c_void, parm: *const c_char) -> f64;
type SetTrackValueFn = unsafe extern "C" fn(track: *mut c_void, parm: *const c_char, val: f64) -> bool;
type IsRealtimeFn = unsafe extern "C" fn() -> c_int;
type FxCountFn = unsafe extern "C" fn(track: *mut c_void) -> c_int;
type FxNameFn = unsafe extern "C" fn(track: *mut c_void, fx: c_int, buf: *mut c_char, len: c_int) -> bool;
type FxOfflineFn = unsafe extern "C" fn(track: *mut c_void, fx: c_int, offline: bool);
type RegisterFn = unsafe extern "C" fn(name: *const c_char, info: *mut c_void) -> c_int;

/// Pending restart, done from REAPER's timer on the main thread – never from inside the
/// instance that is being restarted (its editor would be torn down under our feet)
static RESTART: std::sync::Mutex<Option<(usize, c_int, FxOfflineFn, RegisterFn)>> = std::sync::Mutex::new(None);

extern "C" fn restart_timer() {
    let job = RESTART.lock().ok().and_then(|mut g| g.take());
    if let Some((track, fx, offline, register)) = job {
        // SAFETY: REAPER API on the main thread (timer callback); track and index were valid
        // a moment ago, REAPER ignores an index that no longer exists
        unsafe {
            register(c"-timer".as_ptr(), restart_timer as *mut c_void);
            offline(track as *mut c_void, fx, true);
            offline(track as *mut c_void, fx, false);
        }
    }
}

/// Live state as seen by the audio thread
pub const LIVE_UNKNOWN: u8 = 0;
pub const LIVE_YES: u8 = 1;
pub const LIVE_AHEAD: u8 = 2;

pub struct Reaper {
    api: ReaperApi,
    get_context: Option<GetContextFn>,
    get_value: Option<GetTrackValueFn>,
    set_value: Option<SetTrackValueFn>,
    is_realtime: Option<IsRealtimeFn>,
    fx_count: Option<FxCountFn>,
    fx_name: Option<FxNameFn>,
    fx_offline: Option<FxOfflineFn>,
    register: Option<RegisterFn>,
    /// last result of the audio-thread check while playing (LIVE_*)
    pub live: AtomicU8,
    /// the flag was switched on by the plugin at least once
    pub applied: AtomicBool,
}

// SAFETY: only function pointers and REAPER's host pointer, valid for the plugin's lifetime
unsafe impl Send for Reaper {}
unsafe impl Sync for Reaper {}

impl Reaper {
    pub fn new(api: ReaperApi) -> Self {
        // SAFETY: GetFunc returns either null or a function with the documented signature
        unsafe {
            Self {
                get_context: func(&api, c"clap_get_reaper_context"),
                get_value: func(&api, c"GetMediaTrackInfo_Value"),
                set_value: func(&api, c"SetMediaTrackInfo_Value"),
                is_realtime: func(&api, c"IsInRealTimeAudio"),
                fx_count: func(&api, c"TrackFX_GetCount"),
                fx_name: func(&api, c"TrackFX_GetFXName"),
                fx_offline: func(&api, c"TrackFX_SetOffline"),
                register: func(&api, c"plugin_register"),
                api,
                live: AtomicU8::new(LIVE_UNKNOWN),
                applied: AtomicBool::new(false),
            }
        }
    }

    /// The track this instance sits on (null for item FX, monitoring FX or when unknown)
    fn track(&self) -> Option<*mut c_void> {
        let f = self.get_context?;
        // SAFETY: documented REAPER API (v6.80+), sel 1 = parent track
        let tr = unsafe { f(self.api.clap_host, 1) };
        (!tr.is_null()).then_some(tr)
    }

    /// Is "Prevent anticipative FX" on for our track? `None` if that can't be determined.
    /// Main thread only.
    pub fn prevents_anticipative(&self) -> Option<bool> {
        let tr = self.track()?;
        let get = self.get_value?;
        // SAFETY: valid track pointer from REAPER, NUL-terminated parameter name
        let flags = unsafe { get(tr, c"I_PERFFLAGS".as_ptr()) } as i32;
        Some(flags & PERF_NO_ANTICIPATIVE != 0)
    }

    /// Switch on "Prevent anticipative FX" for our track. Returns Ok(true) if it was changed,
    /// Ok(false) if it was already on. Main thread only.
    pub fn prevent_anticipative(&self) -> Result<bool, &'static str> {
        let tr = self.track().ok_or("no track")?;
        let (get, set) = (self.get_value.ok_or("no API")?, self.set_value.ok_or("no API")?);
        // SAFETY: valid track pointer from REAPER, NUL-terminated parameter name
        unsafe {
            let flags = get(tr, c"I_PERFFLAGS".as_ptr()) as i32;
            if flags & PERF_NO_ANTICIPATIVE != 0 {
                self.applied.store(true, Relaxed);
                return Ok(false);
            }
            if set(tr, c"I_PERFFLAGS".as_ptr(), (flags | PERF_NO_ANTICIPATIVE) as f64) {
                self.applied.store(true, Relaxed);
                Ok(true)
            } else {
                Err("REAPER refused")
            }
        }
    }

    /// Our FX slot on the track: the one MIDI2DMX there (`None` if there are several or none –
    /// then we can't tell which one we are). Main thread only.
    fn own_fx(&self) -> Option<(*mut c_void, c_int)> {
        let (count, name) = (self.fx_count?, self.fx_name?);
        let tr = self.track()?;
        let mut found = None;
        // SAFETY: documented REAPER API, buffer length passed along
        unsafe {
            for i in 0..count(tr) {
                let mut buf = [0 as c_char; 256];
                if name(tr, i, buf.as_mut_ptr(), buf.len() as c_int) {
                    let n = CStr::from_ptr(buf.as_ptr()).to_string_lossy().to_lowercase();
                    if n.contains("midi2dmx") {
                        if found.is_some() {
                            return None;
                        }
                        found = Some(i);
                    }
                }
            }
        }
        found.map(|i| (tr, i))
    }

    /// Can the plugin restart itself here (REAPER, exactly one MIDI2DMX on this track)?
    pub fn can_restart(&self) -> bool {
        self.fx_offline.is_some() && self.register.is_some() && self.own_fx().is_some()
    }

    /// Restart this instance (FX offline and online again) shortly after, from REAPER's timer,
    /// so the DAW picks up new parameters. Main thread only.
    pub fn request_restart(&self) -> bool {
        let (Some(offline), Some(register), Some((tr, fx))) = (self.fx_offline, self.register, self.own_fx()) else {
            return false;
        };
        if let Ok(mut g) = RESTART.lock() {
            *g = Some((tr as usize, fx, offline, register));
        }
        // SAFETY: documented REAPER API; the timer unregisters itself when it ran
        unsafe { register(c"timer".as_ptr(), restart_timer as *mut c_void) != 0 }
    }

    /// Audio thread: remember whether this block is processed live (not rendered ahead).
    #[inline]
    pub fn check_live(&self) {
        if let Some(f) = self.is_realtime {
            // SAFETY: REAPER documents IsInRealTimeAudio for exactly this use
            let rt = unsafe { f() } != 0;
            self.live.store(if rt { LIVE_YES } else { LIVE_AHEAD }, Relaxed);
        }
    }
}

unsafe fn func<T: Copy>(api: &ReaperApi, name: &CStr) -> Option<T> {
    let p = (api.get_func)(name.as_ptr());
    if p.is_null() {
        None
    } else {
        debug_assert_eq!(std::mem::size_of::<T>(), std::mem::size_of::<*mut c_void>());
        Some(std::mem::transmute_copy::<*mut c_void, T>(&p))
    }
}
