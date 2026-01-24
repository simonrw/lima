//! Status types for Lima instances.

use std::fmt;

use crate::sys::LimaStatus as SysLimaStatus;

/// The current status of a Lima instance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Status {
    /// Status is unknown
    Unknown,
    /// Instance is not yet initialized
    Uninitialized,
    /// Instance is currently being installed
    Installing,
    /// Instance is in a broken state
    Broken,
    /// Instance is stopped
    Stopped,
    /// Instance is running
    Running,
}

impl From<SysLimaStatus> for Status {
    fn from(status: SysLimaStatus) -> Self {
        match status {
            SysLimaStatus::LIMA_STATUS_UNINITIALIZED => Status::Uninitialized,
            SysLimaStatus::LIMA_STATUS_INSTALLING => Status::Installing,
            SysLimaStatus::LIMA_STATUS_BROKEN => Status::Broken,
            SysLimaStatus::LIMA_STATUS_STOPPED => Status::Stopped,
            SysLimaStatus::LIMA_STATUS_RUNNING => Status::Running,
            _ => Status::Unknown,
        }
    }
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Status::Unknown => write!(f, "Unknown"),
            Status::Uninitialized => write!(f, "Uninitialized"),
            Status::Installing => write!(f, "Installing"),
            Status::Broken => write!(f, "Broken"),
            Status::Stopped => write!(f, "Stopped"),
            Status::Running => write!(f, "Running"),
        }
    }
}

impl Status {
    /// Returns true if the instance is running.
    pub fn is_running(&self) -> bool {
        matches!(self, Status::Running)
    }

    /// Returns true if the instance is stopped.
    pub fn is_stopped(&self) -> bool {
        matches!(self, Status::Stopped)
    }

    /// Returns true if the instance is in a healthy state (running or stopped).
    pub fn is_healthy(&self) -> bool {
        matches!(self, Status::Running | Status::Stopped)
    }

    /// Returns true if the instance is broken or in an unknown state.
    pub fn is_unhealthy(&self) -> bool {
        matches!(self, Status::Broken | Status::Unknown)
    }
}
