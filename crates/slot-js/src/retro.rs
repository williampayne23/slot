//! The libretro face of the core: one game, drawn in software, with no sound.

use std::ffi::{c_char, c_uint, c_void, CStr};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::engine::Game;
use crate::screen::{H, W};

const GET_SAVE_DIRECTORY: c_uint = 31;
const SET_PIXEL_FORMAT: c_uint = 10;
const PIXEL_FORMAT_XRGB8888: c_uint = 1;
const DEVICE_JOYPAD: c_uint = 1;
const JOYPAD_MASK: c_uint = 256;
const RATE: f64 = 48_000.0;
const FPS: f64 = 60.0;

type Environment = unsafe extern "C" fn(c_uint, *mut c_void) -> bool;
type VideoRefresh = unsafe extern "C" fn(*const c_void, c_uint, c_uint, usize);
type AudioSample = unsafe extern "C" fn(i16, i16);
type AudioBatch = unsafe extern "C" fn(*const i16, usize) -> usize;
type InputPoll = unsafe extern "C" fn();
type InputState = unsafe extern "C" fn(c_uint, c_uint, c_uint, c_uint) -> i16;

#[repr(C)]
pub struct GameInfo {
    path: *const c_char,
    data: *const c_void,
    size: usize,
    meta: *const c_char,
}

#[repr(C)]
pub struct SystemInfo {
    library_name: *const c_char,
    library_version: *const c_char,
    valid_extensions: *const c_char,
    need_fullpath: bool,
    block_extract: bool,
}

#[repr(C)]
pub struct SystemAvInfo {
    base_width: c_uint,
    base_height: c_uint,
    max_width: c_uint,
    max_height: c_uint,
    aspect_ratio: f32,
    fps: f64,
    sample_rate: f64,
}

struct Core {
    environment: Option<Environment>,
    video: Option<VideoRefresh>,
    audio: Option<AudioBatch>,
    poll: Option<InputPoll>,
    input: Option<InputState>,
    game: Option<Held>,
}

/// A game, which QuickJS ties to the thread that runs it.
struct Held(Game);

// SAFETY: a frontend may set a core up on one thread and load and run it on another, but it
// never drives it from two at once; the game is made, run and dropped under the one lock.
unsafe impl Send for Held {}

static CORE: Mutex<Core> = Mutex::new(Core {
    environment: None,
    video: None,
    audio: None,
    poll: None,
    input: None,
    game: None,
});

fn core<R>(f: impl FnOnce(&mut Core) -> R) -> R {
    f(&mut CORE.lock().unwrap_or_else(|e| e.into_inner()))
}

#[no_mangle]
pub extern "C" fn retro_api_version() -> c_uint {
    1
}

#[no_mangle]
pub extern "C" fn retro_set_environment(cb: Environment) {
    core(|c| c.environment = Some(cb));
}

#[no_mangle]
pub extern "C" fn retro_set_video_refresh(cb: VideoRefresh) {
    core(|c| c.video = Some(cb));
}

#[no_mangle]
pub extern "C" fn retro_set_audio_sample(_cb: AudioSample) {}

#[no_mangle]
pub extern "C" fn retro_set_audio_sample_batch(cb: AudioBatch) {
    core(|c| c.audio = Some(cb));
}

#[no_mangle]
pub extern "C" fn retro_set_input_poll(cb: InputPoll) {
    core(|c| c.poll = Some(cb));
}

#[no_mangle]
pub extern "C" fn retro_set_input_state(cb: InputState) {
    core(|c| c.input = Some(cb));
}

#[no_mangle]
pub extern "C" fn retro_init() {}

#[no_mangle]
pub extern "C" fn retro_deinit() {
    core(|c| c.game = None);
}

/// # Safety
/// `info` points at a `retro_system_info` to fill in.
#[no_mangle]
pub unsafe extern "C" fn retro_get_system_info(info: *mut SystemInfo) {
    *info = SystemInfo {
        library_name: c"jsplay".as_ptr(),
        library_version: concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr() as *const c_char,
        valid_extensions: c"json".as_ptr(),
        need_fullpath: true,
        block_extract: false,
    };
}

/// # Safety
/// `info` points at a `retro_system_av_info` to fill in.
#[no_mangle]
pub unsafe extern "C" fn retro_get_system_av_info(info: *mut SystemAvInfo) {
    *info = SystemAvInfo {
        base_width: W as c_uint,
        base_height: H as c_uint,
        max_width: W as c_uint,
        max_height: H as c_uint,
        aspect_ratio: W as f32 / H as f32,
        fps: FPS,
        sample_rate: RATE,
    };
}

#[no_mangle]
pub extern "C" fn retro_set_controller_port_device(_port: c_uint, _device: c_uint) {}

#[no_mangle]
pub extern "C" fn retro_reset() {}

unsafe fn save_dir(environment: Option<Environment>, beside: &Path) -> PathBuf {
    let mut dir: *const c_char = std::ptr::null();
    let told = environment.is_some_and(|env| {
        env(
            GET_SAVE_DIRECTORY,
            &mut dir as *mut *const c_char as *mut c_void,
        )
    });
    if told && !dir.is_null() {
        return PathBuf::from(CStr::from_ptr(dir).to_string_lossy().into_owned());
    }
    beside.to_path_buf()
}

/// # Safety
/// `info` is null or points at a `retro_game_info` whose path is a C string.
#[no_mangle]
pub unsafe extern "C" fn retro_load_game(info: *const GameInfo) -> bool {
    if info.is_null() || (*info).path.is_null() {
        return false;
    }
    let path = PathBuf::from(CStr::from_ptr((*info).path).to_string_lossy().into_owned());
    let environment = core(|c| c.environment);
    if let Some(env) = environment {
        let mut format = PIXEL_FORMAT_XRGB8888;
        env(SET_PIXEL_FORMAT, &mut format as *mut c_uint as *mut c_void);
    }
    let saves = save_dir(environment, path.parent().unwrap_or(Path::new(".")));
    match Game::load(&path, &saves) {
        Ok(game) => {
            core(|c| c.game = Some(Held(game)));
            true
        }
        Err(e) => {
            eprintln!("jsplay: {e}");
            false
        }
    }
}

#[no_mangle]
pub extern "C" fn retro_load_game_special(_: c_uint, _: *const GameInfo, _: usize) -> bool {
    false
}

#[no_mangle]
pub extern "C" fn retro_unload_game() {
    core(|c| c.game = None);
}

#[no_mangle]
pub extern "C" fn retro_run() {
    let (poll, input, video, audio) = core(|c| (c.poll, c.input, c.video, c.audio));
    if let Some(poll) = poll {
        unsafe { poll() };
    }
    let buttons = input.map_or(0, |state| unsafe {
        let mask = state(0, DEVICE_JOYPAD, 0, JOYPAD_MASK) as u16;
        if mask != 0 {
            return mask;
        }
        (0..16).fold(0u16, |m, id| {
            m | ((state(0, DEVICE_JOYPAD, 0, id) != 0) as u16) << id
        })
    });
    // The game is taken out while it runs, so a callback into the core finds it unborrowed.
    let Some(Held(mut game)) = core(|c| c.game.take()) else {
        return;
    };
    game.frame(buttons);
    if let Some(video) = video {
        // A frame nothing was drawn in is the last one again, which a null picture says.
        match game.take_dirty() {
            true => game.with_picture(|px| unsafe {
                video(
                    px.as_ptr() as *const c_void,
                    W as c_uint,
                    H as c_uint,
                    W as usize * 4,
                )
            }),
            false => unsafe { video(std::ptr::null(), W as c_uint, H as c_uint, W as usize * 4) },
        }
    }
    if let Some(audio) = audio {
        let quiet = [0i16; (RATE / FPS) as usize * 2];
        unsafe { audio(quiet.as_ptr(), quiet.len() / 2) };
    }
    core(|c| c.game = Some(Held(game)));
}

#[no_mangle]
pub extern "C" fn retro_serialize_size() -> usize {
    0
}

#[no_mangle]
pub extern "C" fn retro_serialize(_data: *mut c_void, _size: usize) -> bool {
    false
}

#[no_mangle]
pub extern "C" fn retro_unserialize(_data: *const c_void, _size: usize) -> bool {
    false
}

#[no_mangle]
pub extern "C" fn retro_cheat_reset() {}

#[no_mangle]
pub extern "C" fn retro_cheat_set(_index: c_uint, _enabled: bool, _code: *const c_char) {}

#[no_mangle]
pub extern "C" fn retro_get_region() -> c_uint {
    0
}

#[no_mangle]
pub extern "C" fn retro_get_memory_data(_id: c_uint) -> *mut c_void {
    std::ptr::null_mut()
}

#[no_mangle]
pub extern "C" fn retro_get_memory_size(_id: c_uint) -> usize {
    0
}
