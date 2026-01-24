//! Mock implementation of the Lima C API for testing.
//!
//! This module provides a mock implementation of the C API that can be used
//! for testing without requiring the actual C library to be built.

#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]
// Allow unsafe operations in unsafe functions for mock C API
#![allow(unsafe_op_in_unsafe_fn)]

use libc::{c_char, c_int};
use std::collections::HashMap;
use std::ffi::{CStr, CString};
use std::ptr;
use std::sync::Mutex;

// Re-export types from the real sys module when needed
// These are the same types defined in sys.rs
#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum LimaStatus {
    LIMA_STATUS_UNKNOWN = 0,
    LIMA_STATUS_UNINITIALIZED = 1,
    LIMA_STATUS_INSTALLING = 2,
    LIMA_STATUS_BROKEN = 3,
    LIMA_STATUS_STOPPED = 4,
    LIMA_STATUS_RUNNING = 5,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum LimaError {
    LIMA_OK = 0,
    LIMA_ERR_INVALID_HANDLE = -1,
    LIMA_ERR_FAILED_TO_CREATE = -2,
    LIMA_ERR_NOT_FOUND = -3,
    LIMA_ERR_START_FAILED = -4,
    LIMA_ERR_STOP_FAILED = -5,
    LIMA_ERR_INVALID_NAME = -6,
    LIMA_ERR_INTERNAL = -99,
}

#[repr(C)]
#[derive(Debug)]
pub struct LimaInstanceInfo {
    pub name: *mut c_char,
    pub status: *mut c_char,
    pub cpus: c_int,
    pub memory: i64,
    pub disk: i64,
    pub ssh_local_port: c_int,
}

// Mock state
static MOCK_STATE: Mutex<Option<MockState>> = Mutex::new(None);

struct MockState {
    next_handle: c_int,
    instances: HashMap<c_int, MockInstance>,
    errors: HashMap<c_int, String>,
    instance_list: Vec<String>,
}

struct MockInstance {
    name: String,
    status: LimaStatus,
    cpus: c_int,
    memory: i64,
    disk: i64,
    ssh_port: c_int,
}

impl Default for MockState {
    fn default() -> Self {
        MockState {
            next_handle: 1,
            instances: HashMap::new(),
            errors: HashMap::new(),
            instance_list: vec!["default".to_string(), "test".to_string()],
        }
    }
}

fn with_state<F, R>(f: F) -> R
where
    F: FnOnce(&mut MockState) -> R,
{
    let mut lock = MOCK_STATE.lock().unwrap();
    let state = lock.get_or_insert_with(MockState::default);
    f(state)
}

#[no_mangle]
pub unsafe extern "C" fn LimaGetLastError(handle: c_int) -> *mut c_char {
    with_state(|state| {
        if let Some(msg) = state.errors.get(&handle) {
            CString::new(msg.clone()).unwrap().into_raw()
        } else {
            ptr::null_mut()
        }
    })
}

#[no_mangle]
pub unsafe extern "C" fn LimaNew(
    name: *const c_char,
    _config_bytes: *const c_char,
    _config_len: c_int,
) -> c_int {
    let name_str = CStr::from_ptr(name).to_str().unwrap().to_string();

    with_state(|state| {
        let handle = state.next_handle;
        state.next_handle += 1;

        state.instances.insert(
            handle,
            MockInstance {
                name: name_str.clone(),
                status: LimaStatus::LIMA_STATUS_STOPPED,
                cpus: 2,
                memory: 2 * 1024 * 1024 * 1024, // 2GB
                disk: 100 * 1024 * 1024 * 1024, // 100GB
                ssh_port: 60022,
            },
        );

        state.instance_list.push(name_str);
        handle
    })
}

#[no_mangle]
pub unsafe extern "C" fn LimaPrepare(handle: c_int) -> c_int {
    with_state(|state| {
        if state.instances.contains_key(&handle) {
            LimaError::LIMA_OK as c_int
        } else {
            state
                .errors
                .insert(handle, "invalid handle".to_string());
            LimaError::LIMA_ERR_INVALID_HANDLE as c_int
        }
    })
}

#[no_mangle]
pub unsafe extern "C" fn LimaInspect(name: *const c_char) -> c_int {
    let name_str = CStr::from_ptr(name).to_str().unwrap().to_string();

    with_state(|state| {
        // Check if instance exists in the list
        if state.instance_list.contains(&name_str) {
            let handle = state.next_handle;
            state.next_handle += 1;

            state.instances.insert(
                handle,
                MockInstance {
                    name: name_str,
                    status: LimaStatus::LIMA_STATUS_STOPPED,
                    cpus: 2,
                    memory: 2 * 1024 * 1024 * 1024,
                    disk: 100 * 1024 * 1024 * 1024,
                    ssh_port: 60022,
                },
            );

            handle
        } else {
            state.errors.insert(0, "instance not found".to_string());
            LimaError::LIMA_ERR_NOT_FOUND as c_int
        }
    })
}

#[no_mangle]
pub unsafe extern "C" fn LimaStart(handle: c_int) -> c_int {
    with_state(|state| {
        if let Some(instance) = state.instances.get_mut(&handle) {
            instance.status = LimaStatus::LIMA_STATUS_RUNNING;
            LimaError::LIMA_OK as c_int
        } else {
            state
                .errors
                .insert(handle, "invalid handle".to_string());
            LimaError::LIMA_ERR_INVALID_HANDLE as c_int
        }
    })
}

#[no_mangle]
pub unsafe extern "C" fn LimaStop(handle: c_int, _force: c_int) -> c_int {
    with_state(|state| {
        if let Some(instance) = state.instances.get_mut(&handle) {
            instance.status = LimaStatus::LIMA_STATUS_STOPPED;
            LimaError::LIMA_OK as c_int
        } else {
            state
                .errors
                .insert(handle, "invalid handle".to_string());
            LimaError::LIMA_ERR_INVALID_HANDLE as c_int
        }
    })
}

#[no_mangle]
pub unsafe extern "C" fn LimaGetStatus(handle: c_int) -> LimaStatus {
    with_state(|state| {
        state
            .instances
            .get(&handle)
            .map(|i| i.status)
            .unwrap_or(LimaStatus::LIMA_STATUS_UNKNOWN)
    })
}

#[no_mangle]
pub unsafe extern "C" fn LimaGetStatusString(handle: c_int) -> *mut c_char {
    with_state(|state| {
        if let Some(instance) = state.instances.get(&handle) {
            let status_str = match instance.status {
                LimaStatus::LIMA_STATUS_RUNNING => "Running",
                LimaStatus::LIMA_STATUS_STOPPED => "Stopped",
                LimaStatus::LIMA_STATUS_INSTALLING => "Installing",
                LimaStatus::LIMA_STATUS_BROKEN => "Broken",
                LimaStatus::LIMA_STATUS_UNINITIALIZED => "Uninitialized",
                _ => "Unknown",
            };
            CString::new(status_str).unwrap().into_raw()
        } else {
            ptr::null_mut()
        }
    })
}

#[no_mangle]
pub unsafe extern "C" fn LimaGetName(handle: c_int) -> *mut c_char {
    with_state(|state| {
        if let Some(instance) = state.instances.get(&handle) {
            CString::new(instance.name.clone()).unwrap().into_raw()
        } else {
            ptr::null_mut()
        }
    })
}

#[no_mangle]
pub unsafe extern "C" fn LimaGetSSHPort(handle: c_int) -> c_int {
    with_state(|state| {
        state
            .instances
            .get(&handle)
            .map(|i| i.ssh_port)
            .unwrap_or(0)
    })
}

#[no_mangle]
pub unsafe extern "C" fn LimaGetInfo(handle: c_int, info: *mut LimaInstanceInfo) -> c_int {
    with_state(|state| {
        if let Some(instance) = state.instances.get(&handle) {
            (*info).name = CString::new(instance.name.clone()).unwrap().into_raw();
            (*info).status = CString::new("Stopped").unwrap().into_raw();
            (*info).cpus = instance.cpus;
            (*info).memory = instance.memory;
            (*info).disk = instance.disk;
            (*info).ssh_local_port = instance.ssh_port;
            LimaError::LIMA_OK as c_int
        } else {
            state
                .errors
                .insert(handle, "invalid handle".to_string());
            LimaError::LIMA_ERR_INVALID_HANDLE as c_int
        }
    })
}

#[no_mangle]
pub unsafe extern "C" fn LimaFreeInfo(info: *mut LimaInstanceInfo) {
    if !(*info).name.is_null() {
        let _ = CString::from_raw((*info).name);
        (*info).name = ptr::null_mut();
    }
    if !(*info).status.is_null() {
        let _ = CString::from_raw((*info).status);
        (*info).status = ptr::null_mut();
    }
}

#[no_mangle]
pub unsafe extern "C" fn LimaList() -> *mut *mut c_char {
    with_state(|state| {
        let count = state.instance_list.len();
        let size = (count + 1) * std::mem::size_of::<*mut c_char>();
        let arr = libc::malloc(size) as *mut *mut c_char;

        if arr.is_null() {
            return ptr::null_mut();
        }

        let slice = std::slice::from_raw_parts_mut(arr, count + 1);
        for (i, name) in state.instance_list.iter().enumerate() {
            slice[i] = CString::new(name.clone()).unwrap().into_raw();
        }
        slice[count] = ptr::null_mut();

        arr
    })
}

#[no_mangle]
pub unsafe extern "C" fn LimaFreeList(list: *mut *mut c_char) {
    if list.is_null() {
        return;
    }

    let mut i = 0;
    loop {
        let ptr = *list.offset(i);
        if ptr.is_null() {
            break;
        }
        let _ = CString::from_raw(ptr);
        i += 1;
    }

    libc::free(list as *mut _);
}

#[no_mangle]
pub unsafe extern "C" fn LimaFree(handle: c_int) {
    with_state(|state| {
        state.instances.remove(&handle);
        state.errors.remove(&handle);
    });
}

#[no_mangle]
pub unsafe extern "C" fn LimaFreeString(s: *mut c_char) {
    if !s.is_null() {
        let _ = CString::from_raw(s);
    }
}

#[no_mangle]
pub unsafe extern "C" fn LimaNewFromTemplate(template_name: *const c_char) -> c_int {
    let template_str = CStr::from_ptr(template_name).to_str().unwrap().to_string();
    let instance_name = format!("{}-instance", template_str);
    let name = CString::new(instance_name).unwrap();

    LimaNew(name.as_ptr(), ptr::null(), 0)
}

#[no_mangle]
pub unsafe extern "C" fn LimaRefresh(handle: c_int) -> c_int {
    with_state(|state| {
        if state.instances.contains_key(&handle) {
            // In a real implementation, this would re-inspect the instance
            // For mock, we just return success
            LimaError::LIMA_OK as c_int
        } else {
            state
                .errors
                .insert(handle, "invalid handle".to_string());
            LimaError::LIMA_ERR_INVALID_HANDLE as c_int
        }
    })
}

// Test utilities

/// Reset mock state (useful for tests)
#[cfg(test)]
pub fn reset_mock_state() {
    let mut lock = MOCK_STATE.lock().unwrap();
    *lock = Some(MockState::default());
}

/// Set custom instance list for testing
#[cfg(test)]
pub fn set_instance_list(instances: Vec<String>) {
    with_state(|state| {
        state.instance_list = instances;
    });
}

/// Make an instance name fail on inspect (for testing error cases)
#[cfg(test)]
pub fn set_inspect_failure(name: &str) {
    with_state(|state| {
        state.instance_list.retain(|n| n != name);
    });
}
