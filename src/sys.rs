//! Low-level FFI bindings to the Lima C API.
//!
//! This module provides unsafe bindings to the C API exported by Lima.
//! For safe, idiomatic Rust usage, use the high-level wrappers in the parent module.

#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]

use libc::{c_char, c_int};

/// Status constants matching limatype.Status
#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum LimaStatus {
    /// Unknown status
    LIMA_STATUS_UNKNOWN = 0,
    /// Instance is uninitialized
    LIMA_STATUS_UNINITIALIZED = 1,
    /// Instance is currently being installed
    LIMA_STATUS_INSTALLING = 2,
    /// Instance is in a broken state
    LIMA_STATUS_BROKEN = 3,
    /// Instance is stopped
    LIMA_STATUS_STOPPED = 4,
    /// Instance is running
    LIMA_STATUS_RUNNING = 5,
}

/// Error codes returned by Lima API functions
#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum LimaError {
    /// Operation succeeded
    LIMA_OK = 0,
    /// Invalid handle provided
    LIMA_ERR_INVALID_HANDLE = -1,
    /// Failed to create instance
    LIMA_ERR_FAILED_TO_CREATE = -2,
    /// Instance not found
    LIMA_ERR_NOT_FOUND = -3,
    /// Failed to start instance
    LIMA_ERR_START_FAILED = -4,
    /// Failed to stop instance
    LIMA_ERR_STOP_FAILED = -5,
    /// Invalid instance name
    LIMA_ERR_INVALID_NAME = -6,
    /// Internal error
    LIMA_ERR_INTERNAL = -99,
}

/// Instance information structure
#[repr(C)]
#[derive(Debug)]
pub struct LimaInstanceInfo {
    /// Instance name (must be freed with LimaFreeString)
    pub name: *mut c_char,
    /// Instance status string (must be freed with LimaFreeString)
    pub status: *mut c_char,
    /// Number of CPUs
    pub cpus: c_int,
    /// Memory size in bytes
    pub memory: i64,
    /// Disk size in bytes
    pub disk: i64,
    /// SSH local port number
    pub ssh_local_port: c_int,
}

// Link to the Lima static library
#[link(name = "lima", kind = "static")]
extern "C" {
    /// Returns the last error message for the given handle.
    /// Use handle 0 for global errors.
    ///
    /// # Safety
    /// The returned string must be freed with `LimaFreeString`.
    pub fn LimaGetLastError(handle: c_int) -> *mut c_char;

    /// Creates a new Lima instance with the given name and config bytes.
    ///
    /// # Arguments
    /// * `name` - Instance name (null-terminated string)
    /// * `config_bytes` - Configuration data bytes
    /// * `config_len` - Length of configuration data
    ///
    /// # Returns
    /// A handle on success, or a negative error code on failure.
    ///
    /// # Safety
    /// `name` must be a valid null-terminated string.
    /// `config_bytes` must be valid for `config_len` bytes.
    pub fn LimaNew(name: *const c_char, config_bytes: *const c_char, config_len: c_int) -> c_int;

    /// Prepares an instance for starting.
    ///
    /// # Returns
    /// LIMA_OK on success, or a negative error code on failure.
    ///
    /// # Safety
    /// `handle` must be a valid instance handle.
    pub fn LimaPrepare(handle: c_int) -> c_int;

    /// Looks up an existing instance by name.
    ///
    /// # Arguments
    /// * `name` - Instance name (null-terminated string)
    ///
    /// # Returns
    /// A handle on success, or a negative error code on failure.
    ///
    /// # Safety
    /// `name` must be a valid null-terminated string.
    pub fn LimaInspect(name: *const c_char) -> c_int;

    /// Starts the instance.
    ///
    /// # Returns
    /// LIMA_OK on success, or a negative error code on failure.
    ///
    /// # Safety
    /// `handle` must be a valid instance handle.
    pub fn LimaStart(handle: c_int) -> c_int;

    /// Starts the instance with an optional custom guest agent path.
    ///
    /// # Arguments
    /// * `handle` - Instance handle
    /// * `guest_agent_path` - Path to guest agent binary (null-terminated string or NULL)
    ///
    /// # Returns
    /// LIMA_OK on success, or a negative error code on failure.
    ///
    /// # Safety
    /// `handle` must be a valid instance handle.
    /// `guest_agent_path` must be NULL or a valid null-terminated string.
    pub fn LimaStartWithGuestAgent(handle: c_int, guest_agent_path: *const c_char) -> c_int;

    /// Stops the instance.
    ///
    /// # Arguments
    /// * `handle` - Instance handle
    /// * `force` - If non-zero, stops the instance forcibly
    ///
    /// # Returns
    /// LIMA_OK on success, or a negative error code on failure.
    ///
    /// # Safety
    /// `handle` must be a valid instance handle.
    pub fn LimaStop(handle: c_int, force: c_int) -> c_int;

    /// Returns the status of the instance as an enum value.
    ///
    /// # Safety
    /// `handle` must be a valid instance handle.
    pub fn LimaGetStatus(handle: c_int) -> LimaStatus;

    /// Returns the status as a string.
    ///
    /// # Returns
    /// A string that must be freed with `LimaFreeString`.
    ///
    /// # Safety
    /// `handle` must be a valid instance handle.
    pub fn LimaGetStatusString(handle: c_int) -> *mut c_char;

    /// Returns the name of the instance.
    ///
    /// # Returns
    /// A string that must be freed with `LimaFreeString`.
    ///
    /// # Safety
    /// `handle` must be a valid instance handle.
    pub fn LimaGetName(handle: c_int) -> *mut c_char;

    /// Returns the SSH local port for the instance.
    ///
    /// # Returns
    /// The port number, or 0 if the handle is invalid.
    ///
    /// # Safety
    /// `handle` must be a valid instance handle.
    pub fn LimaGetSSHPort(handle: c_int) -> c_int;

    /// Fills the provided info structure with instance details.
    ///
    /// # Returns
    /// LIMA_OK on success, or a negative error code on failure.
    ///
    /// # Safety
    /// `handle` must be a valid instance handle.
    /// `info` must be a valid pointer to a `LimaInstanceInfo` struct.
    /// The string fields in `info` must be freed with `LimaFreeInfo`.
    pub fn LimaGetInfo(handle: c_int, info: *mut LimaInstanceInfo) -> c_int;

    /// Frees the strings in an instance info structure.
    ///
    /// # Safety
    /// `info` must be a valid pointer to a `LimaInstanceInfo` struct
    /// that was previously filled by `LimaGetInfo`.
    pub fn LimaFreeInfo(info: *mut LimaInstanceInfo);

    /// Returns a null-terminated array of instance names.
    ///
    /// # Returns
    /// An array that must be freed with `LimaFreeList`.
    ///
    /// # Safety
    /// The returned array and all strings must be freed with `LimaFreeList`.
    pub fn LimaList() -> *mut *mut c_char;

    /// Frees an array returned by LimaList.
    ///
    /// # Safety
    /// `list` must be a valid pointer returned by `LimaList`.
    pub fn LimaFreeList(list: *mut *mut c_char);

    /// Releases the handle and its associated resources.
    ///
    /// # Safety
    /// `handle` must be a valid instance handle.
    /// The handle must not be used after this call.
    pub fn LimaFree(handle: c_int);

    /// Frees a string returned by other Lima functions.
    ///
    /// # Safety
    /// `s` must be a valid pointer returned by a Lima API function,
    /// or NULL.
    pub fn LimaFreeString(s: *mut c_char);

    /// Creates a new instance from a template name.
    ///
    /// # Arguments
    /// * `template_name` - Template name (null-terminated string)
    ///
    /// # Returns
    /// A handle on success, or a negative error code on failure.
    ///
    /// # Safety
    /// `template_name` must be a valid null-terminated string.
    pub fn LimaNewFromTemplate(template_name: *const c_char) -> c_int;

    /// Creates a new instance from a template name with an optional template base path.
    ///
    /// # Arguments
    /// * `template_name` - Template name (null-terminated string)
    /// * `template_base_path` - Optional template base path (null-terminated string or NULL)
    ///
    /// # Returns
    /// A handle on success, or a negative error code on failure.
    ///
    /// # Safety
    /// `template_name` must be a valid null-terminated string.
    /// `template_base_path` must be NULL or a valid null-terminated string.
    pub fn LimaNewFromTemplateWithPath(
        template_name: *const c_char,
        template_base_path: *const c_char,
    ) -> c_int;

    /// Re-inspects the instance to update its status.
    ///
    /// # Returns
    /// LIMA_OK on success, or a negative error code on failure.
    ///
    /// # Safety
    /// `handle` must be a valid instance handle.
    pub fn LimaRefresh(handle: c_int) -> c_int;

    /// Returns the first valid template path using Lima's template discovery logic.
    ///
    /// # Returns
    /// A string containing the template path that must be freed with `LimaFreeString`,
    /// or NULL if no valid path is found.
    ///
    /// # Safety
    /// The returned string must be freed with `LimaFreeString` if non-NULL.
    pub fn LimaGetTemplatesPath() -> *mut c_char;
}
