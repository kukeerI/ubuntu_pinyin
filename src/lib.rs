use libc::{c_char, c_int, c_void};
use std::ffi::{CStr, CString};
use std::ptr;

mod engine;
mod dictionary;
mod viterbi;
mod user_db;

use engine::{InputContext, PinyinEngine};

lazy_static::lazy_static! {
    static ref ENGINE: std::sync::Mutex<PinyinEngine> = std::sync::Mutex::new(PinyinEngine::new());
}

#[no_mangle]
pub extern "C" fn pinyin_engine_create() -> *mut c_void {
    let engine = Box::new(PinyinEngine::new());
    Box::into_raw(engine) as *mut c_void
}

#[no_mangle]
pub extern "C" fn pinyin_engine_destroy(engine_ptr: *mut c_void) {
    if !engine_ptr.is_null() {
        unsafe {
            Box::from_raw(engine_ptr as *mut PinyinEngine);
        }
    }
}

#[no_mangle]
pub extern "C" fn pinyin_engine_reset(engine_ptr: *mut c_void) {
    if !engine_ptr.is_null() {
        unsafe {
            let engine = &mut *(engine_ptr as *mut PinyinEngine);
            let mut ctx = InputContext::new();
            engine.reset_context(&mut ctx);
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

    let engine = unsafe { &mut *(engine_ptr as *mut PinyinEngine) };
    let mut ctx = InputContext::new();

    if is_backspace != 0 {
        engine.on_backspace(&mut ctx);
    } else {
        let c = ch as u8 as char;
        engine.on_keystroke(&mut ctx, c);
    }

    ctx.candidates.len() as c_int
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

    let engine = unsafe { &*(engine_ptr as *mut PinyinEngine) };
    let ctx = InputContext::new();
    let idx = index as usize;

    if idx >= engine.get_candidates(&ctx).len() {
        return 0;
    }

    let candidate = &engine.get_candidates(&ctx)[idx];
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

    let engine = unsafe { &mut *(engine_ptr as *mut PinyinEngine) };
    let mut ctx = InputContext::new();
    let idx = index as usize;

    if idx >= ctx.candidates.len() {
        return 0;
    }

    engine.on_select_candidate(&mut ctx, idx);
    
    let selected = &ctx.candidates[idx];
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

    let engine = unsafe { &*(engine_ptr as *mut PinyinEngine) };
    let ctx = InputContext::new();
    let preedit = engine.get_preedit(&ctx);
    
    let c_str = CString::new(preedit).unwrap();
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