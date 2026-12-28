//! JNI bindings, the counterpart of `Native.java`.
//!
//! The game lives on the GL thread, the synthesiser on the sound thread. They
//! only share a short list of cues.
#![cfg(target_os = "android")]

use jni::objects::{JClass, JShortArray, JString};
use jni::sys::{jboolean, jfloat, jint, jstring};
use jni::JNIEnv;
use repair_core::app::{App, Check, Touch, Update};
use repair_core::audio::Audio;
use repair_core::bench::Cue;
use repair_core::ear::Sound;
use repair_core::glow;
use std::ffi::{c_char, c_int, c_void, CStr};
use std::sync::Mutex;

static APP: Mutex<Option<App>> = Mutex::new(None);
static AUDIO: Mutex<Option<Audio>> = Mutex::new(None);
static SHARED: Mutex<Shared> = Mutex::new(Shared { cues: Vec::new(), music: 0.0, sound: 0.0, track: 0, muffled: false });

struct Shared {
    cues: Vec<Cue>,
    music: f32,
    sound: f32,
    track: usize,
    muffled: bool,
}

#[link(name = "EGL")]
extern "C" {
    fn eglGetProcAddress(name: *const c_char) -> *const c_void;
}
#[link(name = "dl")]
extern "C" {
    fn dlopen(name: *const c_char, flags: c_int) -> *mut c_void;
    fn dlsym(lib: *mut c_void, name: *const c_char) -> *mut c_void;
}

fn with<R: Default>(f: impl FnOnce(&mut App) -> R) -> R {
    let mut a = APP.lock().unwrap_or_else(|e| e.into_inner());
    a.as_mut().map(f).unwrap_or_default()
}

fn load_gl() -> glow::Context {
    unsafe {
        // eglGetProcAddress may not know core functions on old Android versions.
        let lib = dlopen(c"libGLESv2.so".as_ptr(), 2);
        glow::Context::from_loader_function_cstr(|n: &CStr| {
            let p = if lib.is_null() { std::ptr::null_mut() } else { dlsym(lib, n.as_ptr()) };
            if p.is_null() { eglGetProcAddress(n.as_ptr()) } else { p.cast_const() }
        })
    }
}

fn text(env: &JNIEnv, s: &str) -> jstring {
    env.new_string(s).map_or(std::ptr::null_mut(), |s| s.into_raw())
}

fn string(env: &mut JNIEnv, s: &JString) -> String {
    env.get_string(s).map(Into::into).unwrap_or_default()
}

macro_rules! export {
    ($name:ident ( $env:ident $(, $a:ident : $t:ty)* ) $(-> $r:ty)? $body:block) => {
        #[no_mangle]
        #[allow(unused_mut, unused_variables, non_snake_case)]
        pub extern "system" fn $name(mut $env: JNIEnv, _: JClass $(, $a: $t)*) $(-> $r)? $body
    };
}

export!(Java_io_github_tomiroba_vintik_Native_create(env, locale: JString, save: JString, seed: jint, month: jint, day: jint) {
    let (locale, save) = (string(&mut env, &locale), string(&mut env, &save));
    let mut a = APP.lock().unwrap_or_else(|e| e.into_inner());
    // The process may outlive the activity; the running game is worth keeping.
    if a.is_none() {
        a.insert(App::new(&locale, &save, seed as u32)).play_intro();
    }
    if let Some(a) = a.as_mut() {
        a.set_date(month.max(0) as u32, day.max(0) as u32);
    }
});

export!(Java_io_github_tomiroba_vintik_Native_attach(env) -> jstring {
    match with(|a| unsafe { a.attach(load_gl()) }.err()) {
        None => std::ptr::null_mut(),
        Some(e) => text(&env, &e),
    }
});

export!(Java_io_github_tomiroba_vintik_Native_resize(env, w: jint, h: jint, density: jfloat, l: jfloat, t: jfloat, r: jfloat, b: jfloat) {
    with(|a| a.resize(w, h, density, [l, t, r, b]));
});

// Bit 0: draw another frame. Bits 1 and 2: vibrate lightly or strongly.
export!(Java_io_github_tomiroba_vintik_Native_frame(env, dt: jfloat) -> jint {
    with(|a| {
        a.dirty();
        let more = a.frame(dt);
        let mut bits = i32::from(more);
        for c in &a.cues {
            bits |= match c {
                _ if !a.settings.haptics => 0,
                Cue::Snap | Cue::ScrewIn | Cue::ScrewOut | Cue::Refuse | Cue::Healed | Cue::Win => 4,
                Cue::Tap | Cue::Pick | Cue::Drop | Cue::Ratchet(_) | Cue::Spot(_) | Cue::Oil | Cue::Solder | Cue::Wind | Cue::Stretch(_) | Cue::Listen(Sound::Clicks | Sound::Buzzes, _) => 2,
                _ => 0,
            };
        }
        let mut s = SHARED.lock().unwrap_or_else(|e| e.into_inner());
        s.cues.append(&mut a.cues);
        (s.music, s.sound, s.track, s.muffled) = (a.settings.music * if a.speaking || a.listening() { 0.35 } else { 1.0 }, a.settings.sound, a.settings.track, a.paused());
        bits
    })
});

// Seconds until the next picture is due when the last frame wanted none, negative if there is no need.
export!(Java_io_github_tomiroba_vintik_Native_nap(env) -> jfloat { with(|a| a.nap().unwrap_or(-1.0)) });
export!(Java_io_github_tomiroba_vintik_Native_scale(env) -> jfloat { with(|a| a.render_scale()) });

export!(Java_io_github_tomiroba_vintik_Native_touch(env, action: jint, id: jint, x: jfloat, y: jfloat) {
    let kind = [Touch::Down, Touch::Move, Touch::Up, Touch::Cancel][action.clamp(0, 3) as usize];
    with(|a| a.touch(kind, id, x, y));
});

export!(Java_io_github_tomiroba_vintik_Native_back(env) -> jboolean { with(|a| jboolean::from(a.back())) });
export!(Java_io_github_tomiroba_vintik_Native_suspend(env) { with(App::suspend); });

// Text to store, or null when nothing changed.
export!(Java_io_github_tomiroba_vintik_Native_save(env) -> jstring {
    match with(App::take_save) {
        Some(s) => text(&env, &s),
        None => std::ptr::null_mut(),
    }
});

// Recording to play from the assets, empty to be silent, or null when nothing changed.
export!(Java_io_github_tomiroba_vintik_Native_say(env) -> jstring {
    match with(App::take_say) {
        Some(s) => text(&env, &s),
        None => std::ptr::null_mut(),
    }
});
export!(Java_io_github_tomiroba_vintik_Native_volume(env) -> jfloat { with(|a| a.settings.sound) });
export!(Java_io_github_tomiroba_vintik_Native_speaking(env, on: jboolean) { with(|a| a.speaking = on != 0) });

export!(Java_io_github_tomiroba_vintik_Native_updatable(env) { with(|a| a.check = Some(Check::Idle)) });
export!(Java_io_github_tomiroba_vintik_Native_check(env) -> jboolean { with(|a| jboolean::from(a.take_check())) });

// 0: nothing, 1: loading, 2: installing, 3: failed, 4: this is the latest version, 5: could not look.
export!(Java_io_github_tomiroba_vintik_Native_update(env, state: jint, version: JString, progress: jfloat) {
    let v = string(&mut env, &version);
    with(|a| {
        a.checked(match state {
            4 => Check::Latest(v.clone()),
            5 => Check::Failed,
            _ => Check::Idle,
        });
        a.update = match state {
            1 => Update::Loading(v, progress),
            2 => Update::Installing,
            3 => Update::Failed,
            _ => Update::None,
        };
        a.dirty();
    });
});

export!(Java_io_github_tomiroba_vintik_Native_sound(env, rate: jint, out: JShortArray) {
    let mut audio = AUDIO.lock().unwrap_or_else(|e| e.into_inner());
    let audio = audio.get_or_insert_with(|| Audio::new(rate as u32));
    let cues = {
        let mut s = SHARED.lock().unwrap_or_else(|e| e.into_inner());
        audio.set(s.music, s.sound, s.track, s.muffled);
        std::mem::take(&mut s.cues)
    };
    cues.into_iter().for_each(|c| audio.cue(c));
    let n = env.get_array_length(&out).unwrap_or(0) as usize;
    let mut samples = vec![0i16; n];
    audio.fill(&mut samples);
    let _ = env.set_short_array_region(&out, 0, &samples);
});
