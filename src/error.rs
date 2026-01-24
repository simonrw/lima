//! Error types for Lima operations.

use std::ffi::NulError;
use std::fmt;
use thiserror::Error;

use crate::sys::LimaError as SysLimaError;

/// Result type for Lima operations.
pub type Result<T> = std::result::Result<T, Error>;

/// Errors that can occur when working with Lima instances.
#[derive(Error, Debug)]
pub enum Error {
    /// Invalid handle provided to Lima API
    #[error("invalid instance handle")]
    InvalidHandle,

    /// Failed to create Lima instance
    #[error("failed to create instance: {0}")]
    FailedToCreate(String),

    /// Instance not found
    #[error("instance not found: {0}")]
    NotFound(String),

    /// Failed to start instance
    #[error("failed to start instance: {0}")]
    StartFailed(String),

    /// Failed to stop instance
    #[error("failed to stop instance: {0}")]
    StopFailed(String),

    /// Invalid instance name
    #[error("invalid instance name: {0}")]
    InvalidName(String),

    /// Internal Lima error
    #[error("internal error: {0}")]
    Internal(String),

    /// Unknown error code from Lima API
    #[error("unknown error code: {0}")]
    Unknown(i32),

    /// Error converting Rust string to C string
    #[error("string contains null byte: {0}")]
    NullError(#[from] NulError),

    /// UTF-8 conversion error
    #[error("invalid UTF-8 in string from Lima API")]
    Utf8Error(#[from] std::str::Utf8Error),
}

impl Error {
    /// Converts a Lima error code and optional error message into a Rust error.
    ///
    /// # Arguments
    /// * `code` - The error code from Lima API
    /// * `message` - Optional error message from `LimaGetLastError`
    pub(crate) fn from_code(code: i32, message: Option<String>) -> Self {
        let msg = message.unwrap_or_else(|| String::from("no error message available"));

        match code {
            c if c == SysLimaError::LIMA_ERR_INVALID_HANDLE as i32 => Error::InvalidHandle,
            c if c == SysLimaError::LIMA_ERR_FAILED_TO_CREATE as i32 => Error::FailedToCreate(msg),
            c if c == SysLimaError::LIMA_ERR_NOT_FOUND as i32 => Error::NotFound(msg),
            c if c == SysLimaError::LIMA_ERR_START_FAILED as i32 => Error::StartFailed(msg),
            c if c == SysLimaError::LIMA_ERR_STOP_FAILED as i32 => Error::StopFailed(msg),
            c if c == SysLimaError::LIMA_ERR_INVALID_NAME as i32 => Error::InvalidName(msg),
            c if c == SysLimaError::LIMA_ERR_INTERNAL as i32 => Error::Internal(msg),
            code => Error::Unknown(code),
        }
    }

    /// Checks if an error code indicates success.
    pub(crate) fn is_ok(code: i32) -> bool {
        code == SysLimaError::LIMA_OK as i32
    }
}

impl fmt::Display for SysLimaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SysLimaError::LIMA_OK => write!(f, "OK"),
            SysLimaError::LIMA_ERR_INVALID_HANDLE => write!(f, "invalid handle"),
            SysLimaError::LIMA_ERR_FAILED_TO_CREATE => write!(f, "failed to create"),
            SysLimaError::LIMA_ERR_NOT_FOUND => write!(f, "not found"),
            SysLimaError::LIMA_ERR_START_FAILED => write!(f, "start failed"),
            SysLimaError::LIMA_ERR_STOP_FAILED => write!(f, "stop failed"),
            SysLimaError::LIMA_ERR_INVALID_NAME => write!(f, "invalid name"),
            SysLimaError::LIMA_ERR_INTERNAL => write!(f, "internal error"),
        }
    }
}
