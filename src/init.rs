//! Initialization code for Lima Rust bindings.
//!
//! This module handles automatic discovery of Lima templates using Go's
//! template discovery logic, ensuring consistent behavior with the Go CLI (limactl).

use std::env;
use std::ffi::CStr;
use std::sync::OnceLock;

/// Cached template path discovered at initialization.
static TEMPLATE_PATH: OnceLock<Option<String>> = OnceLock::new();

/// Ensures the Lima library is initialized with template path discovery.
///
/// This function calls into Go's template discovery logic to find template paths,
/// ensuring consistent behavior with the Lima CLI (limactl). It's thread-safe
/// and will only run once, even if called multiple times.
///
/// The function respects user-set LIMA_TEMPLATES_PATH and will not override it.
pub(crate) fn ensure_initialized() {
    let _ = TEMPLATE_PATH.get_or_init(init_templates_path);
}

/// Gets the discovered template path, if any.
#[cfg(feature = "c-library")]
pub(crate) fn get_template_path() -> Option<&'static str> {
    ensure_initialized();
    TEMPLATE_PATH.get().and_then(|opt| opt.as_deref())
}

/// Discovers and returns the template path using Go's template discovery logic.
/// Returns None if user has set LIMA_TEMPLATES_PATH (we'll use that instead),
/// or Some(path) if we discovered a valid path.
#[cfg(feature = "c-library")]
fn init_templates_path() -> Option<String> {
    // Respect user's choice - if they set LIMA_TEMPLATES_PATH, use that instead
    if env::var("LIMA_TEMPLATES_PATH").is_ok() {
        return None;
    }

    // Call Go's template discovery function to get the first valid template path
    let path_ptr = unsafe { crate::sys::LimaGetTemplatesPath() };

    if !path_ptr.is_null() {
        unsafe {
            let path = CStr::from_ptr(path_ptr)
                .to_str()
                .ok()
                .map(|s| s.to_string());
            // Free the string allocated by Go
            crate::sys::LimaFreeString(path_ptr);
            path
        }
    } else {
        None
    }
}

/// No-op initialization for mock implementation (when c-library feature is not enabled).
#[cfg(not(feature = "c-library"))]
fn init_templates_path() -> Option<String> {
    None
}

/// No-op for mock implementation
#[cfg(not(feature = "c-library"))]
pub(crate) fn get_template_path() -> Option<&'static str> {
    None
}
