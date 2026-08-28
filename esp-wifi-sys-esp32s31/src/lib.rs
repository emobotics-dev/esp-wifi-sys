#![no_std]
#![doc(html_logo_url = "https://avatars.githubusercontent.com/u/46717278")]
// bindgen generated code
#![allow(unnecessary_transmutes)]

pub mod c_types;
mod fmt;
pub mod include;

#[cfg(feature = "sys-logs")]
#[no_mangle]
extern "C" fn __esp_radio_printf(tag: *const core::ffi::c_char, msg: *const core::ffi::c_char) {
    unsafe {
        info!("{} {}", core::ffi::CStr::from_ptr(tag).to_str().unwrap(), core::ffi::CStr::from_ptr(msg).to_str().unwrap());
    }
}

#[cfg(not(feature = "sys-logs"))]
#[no_mangle]
extern "C" fn __esp_radio_printf(_tag: *const core::ffi::c_char, _msg: *const core::ffi::c_char) {
    // nothing
}

// ── stdout shims ────────────────────────────────────────────────────────────
//
// The ESP32-S31 blobs reference three stdio functions that write to `stdout`:
// `puts`, `putchar` and `fwrite`. This crate links picolibc for the printf
// family, and picolibc leaves `stdout` as a *weak* symbol for the application
// to define. Nothing did, so it resolved to null and picolibc's `puts` faulted
// dereferencing the stream:
//
//     Exception 'Load access fault (5)' mepc=<puts>, mtval=0x00000014
//
// 0x14 is the `lock` field of `struct __file` on this build of picolibc, i.e.
// `puts` locking a null stream. The crash landed on the first Wi-Fi call, in
// `WifiController::new`.
//
// Defining them here fixes it without needing to know `struct __file` at all:
// archive members are pulled on demand, so with these present the linker never
// takes picolibc's versions, and the blobs' diagnostics reach `log` like every
// other message instead of going to a stream that was never set up.
//
// `snprintf`, `sprintf` and `vsnprintf` are deliberately NOT shimmed -- they
// write into a caller's buffer, never touch `stdout`, and picolibc's are
// correct.

/// `int puts(const char *)`
#[no_mangle]
unsafe extern "C" fn puts(s: *const core::ffi::c_char) -> core::ffi::c_int {
    if !s.is_null() {
        if let Ok(msg) = unsafe { core::ffi::CStr::from_ptr(s) }.to_str() {
            info!("{}", msg);
        }
    }
    0
}

/// `int putchar(int)`
#[no_mangle]
extern "C" fn putchar(c: core::ffi::c_int) -> core::ffi::c_int {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let byte = c as u8;
    if let Ok(msg) = core::str::from_utf8(&[byte]) {
        info!("{}", msg);
    }
    c
}

/// `size_t fwrite(const void *, size_t, size_t, FILE *)`
///
/// The stream argument is ignored: the only stream the blobs write to is
/// `stdout`, which is exactly the one that does not exist.
#[no_mangle]
unsafe extern "C" fn fwrite(
    ptr: *const core::ffi::c_void,
    size: usize,
    nmemb: usize,
    _stream: *mut core::ffi::c_void,
) -> usize {
    let Some(len) = size.checked_mul(nmemb) else { return 0 };
    if ptr.is_null() || len == 0 {
        return 0;
    }
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), len) };
    info!("{}", str::from_utf8(bytes).unwrap_or("<non-utf8 blob output>"));
    nmemb
}
