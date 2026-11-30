//! Memory helpers shared by the engine module and style plugins.
//!
//! The host writes UTF-8 input into memory from `wf_alloc`, calls an export, and gets back
//! a `u64` packing `(ptr << 32) | len` of a UTF-8 result, which it frees with `wf_free`.

use std::alloc::{Layout, alloc as raw_alloc, dealloc};

fn layout(len: u32) -> Layout {
    Layout::from_size_align(len as usize, 1).expect("buffer too large")
}

/// Allocates `len` bytes for the host to write into.
pub fn alloc(len: u32) -> *mut u8 {
    if len == 0 {
        return std::ptr::NonNull::<u8>::dangling().as_ptr();
    }
    unsafe { raw_alloc(layout(len)) }
}

/// Frees a buffer made by [`alloc`] or [`output`].
///
/// # Safety
/// `ptr` must come from [`alloc`] or [`output`] with the same `len`, and be freed once.
pub unsafe fn free(ptr: *mut u8, len: u32) {
    if len == 0 || ptr.is_null() {
        return;
    }
    unsafe { dealloc(ptr, layout(len)) }
}

/// Reads and frees an input buffer the host wrote.
///
/// # Safety
/// `ptr`/`len` must describe a live buffer from [`alloc`].
pub unsafe fn take_input(ptr: *mut u8, len: u32) -> String {
    if len == 0 {
        return String::new();
    }
    let text = unsafe { String::from_utf8_lossy(std::slice::from_raw_parts(ptr, len as usize)).into_owned() };
    unsafe { free(ptr, len) };
    text
}

/// Copies `text` into a fresh buffer and packs its address and length for the host.
pub fn output(text: &str) -> u64 {
    let bytes = text.as_bytes();
    let len = bytes.len() as u32;
    let ptr = alloc(len);
    if len > 0 {
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len()) };
    }
    ((ptr as usize as u64) << 32) | len as u64
}

pub fn to_json<T: serde::Serialize>(value: &T) -> String {
    serde_json::to_string(value).unwrap_or_else(|e| format!("{{\"error\":\"{e}\"}}"))
}

pub fn from_json<T: serde::de::DeserializeOwned>(text: &str) -> Result<T, String> {
    serde_json::from_str(text).map_err(|e| e.to_string())
}
