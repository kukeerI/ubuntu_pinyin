//! Smart Pinyin Engine - C API
//! 
//! This module exports a flat C API for the Pinyin input engine.
//! All functions use a global singleton engine instance protected by a Mutex.
//! 
//! Memory Management:
//! - Strings returned by engine_get_preedit() and engine_get_candidate() are allocated
//!   by Rust using CString::into_raw(). The caller (C++ side) is responsible for
//!   calling engine_free_string() to release the memory and prevent leaks.
//! 
//! Thread Safety:
//! - The global engine instance is protected by a std::sync::Mutex.
//! - All exported functions acquire the lock before accessing the engine.

use libc::{c_char, c_int, c_uint};
use log::{debug, info, warn, error};
use std::ffi::{CStr, CString};
use std::ptr;
use std::sync::{Mutex, Once};

mod engine;
mod dictionary;
mod viterbi;
mod user_db;
mod pinyin;
mod segmenter;
mod mmap_loader;
mod fst_loader;

use engine::{InputContext, PinyinEngine};

/// Logging initialization flag
static LOG_INIT: Once = Once::new();

/// Global engine instance with thread-safe access
/// 
/// # Safety
/// The Mutex ensures thread-safe access to the engine state.
/// The engine is lazily initialized on first use.
lazy_static::lazy_static! {
    static ref ENGINE: Mutex<Option<PinyinEngine>> = Mutex::new(None);
    static ref CONTEXT: Mutex<InputContext> = Mutex::new(InputContext::new());
    /// Track allocated string pointers to prevent double-free
    static ref ALLOCATED_PTRS: Mutex<std::collections::HashSet<usize>> = Mutex::new(std::collections::HashSet::new());
}

/// Register a pointer in the tracking pool
/// # Safety
/// Caller must ensure the pointer is valid and will be freed via engine_free_string
unsafe fn register_ptr(ptr: *mut c_char) {
    ALLOCATED_PTRS.lock().unwrap().insert(ptr as usize);
    debug!("Registered pointer: {:p}", ptr);
}

/// Unregister a pointer from the tracking pool
/// Returns true if the pointer was found and removed
fn unregister_ptr(ptr: *mut c_char) -> bool {
    let removed = ALLOCATED_PTRS.lock().unwrap().remove(&(ptr as usize));
    if removed {
        debug!("Unregistered pointer: {:p}", ptr);
    } else {
        warn!("Pointer not found in tracking pool: {:p} (possible double-free)", ptr);
    }
    removed
}

/// Initialize logging system
fn init_logging() {
    LOG_INIT.call_once(|| {
        env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
        info!("Smart Pinyin Engine - Logging initialized");
    });
}

/// Initialize the pinyin engine and load FST dictionaries.
/// 
/// # Safety
/// This function is thread-safe. It initializes the global engine instance
/// if it hasn't been initialized yet.
/// 
/// # Returns
/// void - No return value
#[no_mangle]
pub extern "C" fn engine_init() {
    init_logging();
    
    info!("══════════════════════════════════════════════");
    info!("engine_init() - START: Initializing Smart Pinyin Engine");
    info!("engine_init() - Timestamp: {:?}", std::time::SystemTime::now());
    
    let start_time = std::time::Instant::now();
    
    info!("engine_init() - Step 1: Acquiring engine mutex...");
    let mut engine_guard = ENGINE.lock().unwrap();
    info!("engine_init() - Step 1: Engine mutex acquired");
    
    info!("engine_init() - Step 2: Acquiring context mutex...");
    let mut context_guard = CONTEXT.lock().unwrap();
    info!("engine_init() - Step 2: Context mutex acquired");
    
    if engine_guard.is_none() {
        info!("engine_init() - Step 3: Creating new engine instance...");
        match PinyinEngine::new() {
            Ok(engine) => {
                *engine_guard = Some(engine);
                *context_guard = InputContext::new();
                
                let elapsed = start_time.elapsed();
                info!("engine_init() - Step 4: Engine created successfully");
                info!("engine_init() - Step 5: Context initialized");
                info!("engine_init() - SUCCESS: Engine initialized in {:?}", elapsed);
                debug!("engine_init() - Engine state: initialized");
                debug!("engine_init() - Context state: {:?}", context_guard);
            },
            Err(e) => {
                let elapsed = start_time.elapsed();
                error!("engine_init() - FAILED: Engine creation failed: {}", e);
                error!("engine_init() - Elapsed time: {:?}", elapsed);
            }
        }
    } else {
        warn!("engine_init() - WARNING: Engine already initialized, skipping");
        debug!("engine_init() - Current engine state: already initialized");
    }
    
    info!("engine_init() - END: Initialization sequence complete");
    info!("══════════════════════════════════════════════");
}

/// Process a keyboard key event.
/// 
/// # Safety
/// This function is thread-safe. It acquires the engine mutex before processing.
/// 
/// # Parameters
/// - `key_ascii`: ASCII value of the key (0-127)
/// - `is_release`: Boolean indicating if this is a key release event (0 = press, non-0 = release)
/// 
/// # Returns
/// - `true` (non-zero): Key was processed/intercepted by the engine
/// - `false` (zero): Key was not processed and should be passed through
#[no_mangle]
pub extern "C" fn engine_process_key(key_ascii: c_uint, is_release: c_int) -> c_int {
    init_logging();
    
    let key_char = key_ascii as u8 as char;
    
    debug!("──────────────────────────────────────────────");
    debug!("engine_process_key() - START: Key event received");
    debug!("engine_process_key() - Key ASCII: {} (0x{:02X})", key_ascii, key_ascii);
    debug!("engine_process_key() - Key char: '{}'", key_char);
    debug!("engine_process_key() - Is release: {}", is_release != 0);
    
    // Ignore key release events
    if is_release != 0 {
        debug!("engine_process_key() - SKIP: Key release event");
        debug!("engine_process_key() - END: Returning 0 (not intercepted)");
        return 0;
    }
    
    // Check if it's a valid alphabetic character (a-z, A-Z)
    if !key_char.is_ascii_alphabetic() {
        debug!("engine_process_key() - SKIP: Non-alphabetic character");
        debug!("engine_process_key() - END: Returning 0 (not intercepted)");
        return 0;
    }
    
    info!("engine_process_key() - Processing alphabetic key: '{}'", key_char);
    
    // Lock engine and context for processing
    debug!("engine_process_key() - Acquiring engine mutex...");
    let mut engine_guard = ENGINE.lock().unwrap();
    debug!("engine_process_key() - Engine mutex acquired");
    
    debug!("engine_process_key() - Acquiring context mutex...");
    let mut context_guard = CONTEXT.lock().unwrap();
    debug!("engine_process_key() - Context mutex acquired");
    
    let result = match engine_guard.as_mut() {
        Some(engine) => {
            debug!("engine_process_key() - Engine is initialized, processing keystroke...");
            
            let pre_process_buffer = context_guard.input_buffer.clone();
            debug!("engine_process_key() - Pre-process buffer: '{}'", pre_process_buffer);
            
            // Process the keystroke
            engine.on_keystroke(&mut context_guard, key_char);
            
            let post_process_buffer = context_guard.input_buffer.clone();
            let candidate_count = context_guard.candidates.len();
            
            debug!("engine_process_key() - Post-process buffer: '{}'", post_process_buffer);
            debug!("engine_process_key() - Generated {} candidates", candidate_count);
            
            if candidate_count > 0 {
                debug!("engine_process_key() - First 3 candidates: {:?}", 
                       context_guard.candidates.iter().take(3).collect::<Vec<_>>());
            }
            
            info!("engine_process_key() - SUCCESS: Key processed, {} candidates", candidate_count);
            1
        },
        None => {
            error!("engine_process_key() - ERROR: Engine not initialized!");
            error!("engine_process_key() - ERROR: Call engine_init() before processing keys");
            0
        }
    };
    
    debug!("engine_process_key() - END: Returning {}", result);
    debug!("──────────────────────────────────────────────");
    
    result
}

/// Get the current pre-edit text (uncommitted pinyin input).
/// 
/// # Safety
/// The returned string is allocated by Rust and must be freed by the caller
/// using engine_free_string().
/// 
/// # Returns
/// - Pointer to a null-terminated C string containing the pre-edit text
/// - NULL if engine is not initialized or pre-edit is empty
/// 
/// # Memory
/// The caller owns the returned string and must call engine_free_string()
/// to release the memory.
#[no_mangle]
pub extern "C" fn engine_get_preedit() -> *mut c_char {
    init_logging();
    
    let context_guard = CONTEXT.lock().unwrap();
    let preedit = context_guard.preedit_text.clone();
    
    if preedit.is_empty() {
        debug!("engine_get_preedit() - Preedit is empty");
        return ptr::null_mut();
    }
    
    debug!("engine_get_preedit() - Returning: '{}'", preedit);
    
    // Convert to C string and transfer ownership to caller
    match CString::new(preedit) {
        Ok(c_str) => {
            let ptr = c_str.into_raw();
            unsafe { register_ptr(ptr) };
            ptr
        },
        Err(e) => {
            error!("engine_get_preedit() - Failed to create CString: {}", e);
            ptr::null_mut()
        }
    }
}

/// Get the number of current candidates.
/// 
/// # Safety
/// This function is thread-safe.
/// 
/// # Returns
/// - Number of candidates available
/// - 0 if engine is not initialized or no candidates
#[no_mangle]
pub extern "C" fn engine_get_candidate_count() -> c_int {
    init_logging();
    
    let context_guard = CONTEXT.lock().unwrap();
    let count = context_guard.candidates.len() as c_int;
    
    debug!("engine_get_candidate_count() - {} candidates", count);
    count
}

/// Get the candidate at the specified index.
/// 
/// # Safety
/// The returned string is allocated by Rust and must be freed by the caller
/// using engine_free_string().
/// 
/// # Parameters
/// - `index`: Zero-based index of the candidate to retrieve
/// 
/// # Returns
/// - Pointer to a null-terminated C string containing the candidate
/// - NULL if index is out of bounds or engine is not initialized
/// 
/// # Memory
/// The caller owns the returned string and must call engine_free_string()
/// to release the memory.
#[no_mangle]
pub extern "C" fn engine_get_candidate(index: c_int) -> *mut c_char {
    init_logging();
    
    let idx = index as usize;
    debug!("engine_get_candidate() - Getting candidate at index {}", idx);
    
    let context_guard = CONTEXT.lock().unwrap();
    
    if idx >= context_guard.candidates.len() {
        warn!("engine_get_candidate() - Index {} out of bounds (max {})", idx, context_guard.candidates.len());
        return ptr::null_mut();
    }
    
    let candidate = &context_guard.candidates[idx];
    debug!("engine_get_candidate() - Returning: '{}'", candidate);
    
    // Convert to C string and transfer ownership to caller
    match CString::new(candidate.clone()) {
        Ok(c_str) => {
            let ptr = c_str.into_raw();
            unsafe { register_ptr(ptr) };
            ptr
        },
        Err(e) => {
            error!("engine_get_candidate() - Failed to create CString: {}", e);
            ptr::null_mut()
        }
    }
}

/// Free a string allocated by the engine.
/// 
/// # Safety
/// This function must be called exactly once for each string returned by
/// engine_get_preedit(), engine_get_candidate(), or engine_select_candidate().
/// The pointer must have been allocated by the engine and not previously freed.
/// 
/// # Parameters
/// - `ptr`: Pointer to the string to free (must be from engine_get_preedit(), 
///          engine_get_candidate(), or engine_select_candidate())
#[no_mangle]
pub extern "C" fn engine_free_string(ptr: *mut c_char) {
    if ptr.is_null() {
        debug!("engine_free_string() - Null pointer passed, ignoring");
        return;
    }
    
    debug!("engine_free_string() - Attempting to free string at {:p}", ptr);
    
    // Check if this pointer was allocated by the engine
    if !unregister_ptr(ptr) {
        // Pointer not found in tracking pool - potential double-free or invalid pointer
        warn!("engine_free_string() - Pointer {:p} not found in tracking pool, skipping free to prevent undefined behavior", ptr);
        return;
    }
    
    // Convert raw pointer back to CString to properly deallocate
    unsafe {
        let _ = CString::from_raw(ptr);
    }
    
    debug!("engine_free_string() - String at {:p} freed successfully", ptr);
}

/// Reset the engine state (clear input buffer and candidates).
/// 
/// # Safety
/// This function is thread-safe.
#[no_mangle]
pub extern "C" fn engine_reset() {
    init_logging();
    debug!("engine_reset() - Resetting engine state");
    
    let mut engine_guard = ENGINE.lock().unwrap();
    let mut context_guard = CONTEXT.lock().unwrap();
    
    if let Some(engine) = engine_guard.as_mut() {
        engine.reset_context(&mut context_guard);
        debug!("engine_reset() - Engine state reset successfully");
    } else {
        warn!("engine_reset() - Engine not initialized, ignoring");
    }
}

/// Select a candidate and commit it to output.
/// 
/// # Safety
/// This function is thread-safe.
/// 
/// # Parameters
/// - `index`: Zero-based index of the candidate to select
/// 
/// # Returns
/// - Pointer to the committed text (or NULL if failed)
/// 
/// # Memory
/// The caller owns the returned string and must call engine_free_string()
/// to release the memory.
#[no_mangle]
pub extern "C" fn engine_select_candidate(index: c_int) -> *mut c_char {
    init_logging();
    
    let idx = index as usize;
    debug!("engine_select_candidate() - Selecting candidate at index {}", idx);
    
    let mut engine_guard = ENGINE.lock().unwrap();
    let mut context_guard = CONTEXT.lock().unwrap();
    
    if idx >= context_guard.candidates.len() {
        warn!("engine_select_candidate() - Index {} out of bounds", idx);
        return ptr::null_mut();
    }
    
    let selected = context_guard.candidates[idx].clone();
    
    if let Some(engine) = engine_guard.as_mut() {
        engine.on_select_candidate(&mut context_guard, idx);
        
        debug!("engine_select_candidate() - Selected: '{}'", selected);
        
        // Return the committed text
        match CString::new(selected) {
            Ok(c_str) => {
                let ptr = c_str.into_raw();
                unsafe { register_ptr(ptr) };
                ptr
            },
            Err(e) => {
                error!("engine_select_candidate() - Failed to create CString: {}", e);
                ptr::null_mut()
            }
        }
    } else {
        error!("engine_select_candidate() - Engine not initialized");
        ptr::null_mut()
    }
}

/// Process a backspace key event.
/// 
/// # Safety
/// This function is thread-safe.
/// 
/// # Returns
/// - `true` (non-zero): Backspace was processed
/// - `false` (zero): Engine not initialized
#[no_mangle]
pub extern "C" fn engine_backspace() -> c_int {
    init_logging();
    debug!("engine_backspace() - Processing backspace");
    
    let mut engine_guard = ENGINE.lock().unwrap();
    let mut context_guard = CONTEXT.lock().unwrap();
    
    match engine_guard.as_mut() {
        Some(engine) => {
            engine.on_backspace(&mut context_guard);
            1
        },
        None => {
            error!("engine_backspace() - Engine not initialized");
            0
        }
    }
}
