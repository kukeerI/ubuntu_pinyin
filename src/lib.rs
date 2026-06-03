use libc::{c_char, c_int, c_void};
use log::{debug, info, warn, error};
use std::ffi::{CStr, CString};
use std::ptr;
use std::sync::Once;

mod engine;
mod dictionary;
mod viterbi;
mod user_db;
mod pinyin;
mod mmap_loader;
mod fst_loader;

use engine::{InputContext, PinyinEngine};

static LOG_INIT: Once = Once::new();

fn init_logging() {
    LOG_INIT.call_once(|| {
        env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
        info!("Smart Pinyin Engine - Logging initialized");
    });
}

struct EngineHandle {
    engine: PinyinEngine,
    context: InputContext,
}

#[no_mangle]
pub extern "C" fn pinyin_engine_create() -> *mut c_void {
    init_logging();
    info!("pinyin_engine_create() - Creating new engine instance");
    
    let start_time = std::time::Instant::now();
    let handle = Box::new(EngineHandle {
        engine: PinyinEngine::new(),
        context: InputContext::new(),
    });
    let elapsed = start_time.elapsed();
    
    info!("pinyin_engine_create() - Engine created successfully in {:?}", elapsed);
    debug!("pinyin_engine_create() - Engine pointer: {:p}", handle.as_ref());
    
    Box::into_raw(handle) as *mut c_void
}

#[no_mangle]
pub extern "C" fn pinyin_engine_destroy(engine_ptr: *mut c_void) {
    if engine_ptr.is_null() {
        warn!("pinyin_engine_destroy() - Null engine pointer passed");
        return;
    }
    
    info!("pinyin_engine_destroy() - Destroying engine instance: {:p}", engine_ptr);
    
    unsafe {
        Box::from_raw(engine_ptr as *mut EngineHandle);
    }
    
    info!("pinyin_engine_destroy() - Engine destroyed successfully");
}

#[no_mangle]
pub extern "C" fn pinyin_engine_reset(engine_ptr: *mut c_void) {
    if !engine_ptr.is_null() {
        unsafe {
            let handle = &mut *(engine_ptr as *mut EngineHandle);
            handle.engine.reset_context(&mut handle.context);
        }
    }
}

#[no_mangle]
pub extern "C" fn pinyin_engine_process_key(
    engine_ptr: *mut c_void,
    ch: c_char,
    is_backspace: c_int,
) -> c_int {
    if engine_ptr.is_null() {
        return 0;
    }

    let handle = unsafe { &mut *(engine_ptr as *mut EngineHandle) };

    if is_backspace != 0 {
        handle.engine.on_backspace(&mut handle.context);
    } else {
        let c = ch as u8 as char;
        handle.engine.on_keystroke(&mut handle.context, c);
    }

    handle.context.candidates.len() as c_int
}

#[no_mangle]
pub extern "C" fn pinyin_engine_get_candidate(
    engine_ptr: *mut c_void,
    index: c_int,
    out_str: *mut *mut c_char,
) -> c_int {
    if engine_ptr.is_null() || out_str.is_null() {
        return 0;
    }

    let handle = unsafe { &*(engine_ptr as *mut EngineHandle) };
    let idx = index as usize;

    if idx >= handle.context.candidates.len() {
        return 0;
    }

    let candidate = &handle.context.candidates[idx];
    let c_str = CString::new(candidate.clone()).unwrap();
    unsafe {
        *out_str = c_str.into_raw();
    }

    candidate.len() as c_int
}

#[no_mangle]
pub extern "C" fn pinyin_engine_select_candidate(
    engine_ptr: *mut c_void,
    index: c_int,
    out_str: *mut *mut c_char,
) -> c_int {
    if engine_ptr.is_null() || out_str.is_null() {
        return 0;
    }

    let handle = unsafe { &mut *(engine_ptr as *mut EngineHandle) };
    let idx = index as usize;

    if idx >= handle.context.candidates.len() {
        return 0;
    }

    let selected = handle.context.candidates[idx].clone();
    handle.engine.on_select_candidate(&mut handle.context, idx);
    
    let c_str = CString::new(selected.clone()).unwrap();
    unsafe {
        *out_str = c_str.into_raw();
    }

    selected.len() as c_int
}

#[no_mangle]
pub extern "C" fn pinyin_engine_get_preedit(
    engine_ptr: *mut c_void,
    out_str: *mut *mut c_char,
) -> c_int {
    if engine_ptr.is_null() || out_str.is_null() {
        return 0;
    }

    let handle = unsafe { &*(engine_ptr as *mut EngineHandle) };
    let preedit = handle.context.preedit_text.clone();
    
    let c_str = CString::new(preedit.clone()).unwrap();
    unsafe {
        *out_str = c_str.into_raw();
    }

    preedit.len() as c_int
}

#[no_mangle]
pub extern "C" fn pinyin_engine_free_string(ptr: *mut c_char) {
    if !ptr.is_null() {
        unsafe {
            let _ = CString::from_raw(ptr);
        }
    }
}