//! # Lima Rust Bindings
//!
//! This crate provides safe, idiomatic Rust bindings for [Lima](https://github.com/lima-vm/lima),
//! a tool for running Linux virtual machines on macOS with automatic file sharing and port forwarding.
//!
//! ## Features
//!
//! - **Safe API**: Wraps the unsafe C API with Rust's type system and safety guarantees
//! - **Idiomatic**: Uses Result types, RAII patterns, and iterator-based APIs
//! - **Well-documented**: Comprehensive documentation with examples
//! - **Zero-cost abstractions**: No runtime overhead compared to using the C API directly
//!
//! ## Usage
//!
//! Add this to your `Cargo.toml`:
//!
//! ```toml
//! [dependencies]
//! lima = "0.1"
//! ```
//!
//! ## Quick Start
//!
//! ```no_run
//! use lima::{Instance, Result};
//!
//! fn main() -> Result<()> {
//!     // List all instances
//!     let instances = Instance::list()?;
//!     println!("Found {} instances", instances.len());
//!
//!     // Open an existing instance
//!     let instance = Instance::inspect("default")?;
//!
//!     // Start the instance
//!     instance.start()?;
//!
//!     // Check the status
//!     println!("Status: {}", instance.status());
//!
//!     // Get detailed information
//!     let info = instance.info()?;
//!     println!("CPUs: {}, Memory: {} GB", info.cpus, info.memory / 1_073_741_824);
//!     println!("SSH port: {}", info.ssh_local_port);
//!
//!     // Stop the instance
//!     instance.stop(false)?;
//!
//!     Ok(())
//! }
//! ```
//!
//! ## Creating Instances
//!
//! You can create instances from templates or custom configurations:
//!
//! ```no_run
//! use lima::Instance;
//!
//! // Create from a template - templates are automatically discovered
//! // at standard installation paths (/opt/homebrew/share/lima/templates, etc.)
//! let instance = Instance::from_template("default")?;
//! instance.start()?;
//!
//! // Create with custom configuration
//! let config = br#"{"cpus": 4, "memory": "4GiB", "disk": "100GiB"}"#;
//! let instance = Instance::new("my-vm", config)?;
//! instance.start()?;
//! # Ok::<(), lima::Error>(())
//! ```
//!
//! **Note:** Template discovery is automatic. The library searches standard
//! installation paths and sets `LIMA_TEMPLATES_PATH` if needed. You can
//! override this by setting `LIMA_TEMPLATES_PATH` before calling any Lima
//! functions.
//!
//! ## Error Handling
//!
//! All operations that can fail return a `Result<T, Error>`:
//!
//! ```no_run
//! use lima::{Instance, Error};
//!
//! match Instance::inspect("nonexistent") {
//!     Ok(instance) => println!("Found instance"),
//!     Err(Error::NotFound(msg)) => println!("Instance not found: {}", msg),
//!     Err(e) => println!("Other error: {}", e),
//! }
//! # Ok::<(), lima::Error>(())
//! ```
//!
//! ## Thread Safety
//!
//! `Instance` is both `Send` and `Sync`, allowing safe concurrent access
//! from multiple threads. The underlying C API uses mutexes for thread safety.
//!
//! ## Memory Management
//!
//! All resources are automatically managed:
//! - Instance handles are freed when dropped
//! - C strings are properly allocated and freed
//! - No manual memory management required

#![warn(missing_docs)]
#![deny(unsafe_op_in_unsafe_fn)]

mod error;
mod init;
mod instance;
mod status;

// Use real FFI implementation when c-library feature is enabled
#[cfg(feature = "c-library")]
mod sys;

// Use mock implementation by default (for development and testing)
#[cfg(not(feature = "c-library"))]
#[path = "sys_mock.rs"]
mod sys;

// Re-export public API
pub use error::{Error, Result};
pub use instance::{find_guest_agent, Instance, InstanceInfo};
pub use status::Status;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_status_display() {
        assert_eq!(Status::Running.to_string(), "Running");
        assert_eq!(Status::Stopped.to_string(), "Stopped");
    }

    #[test]
    fn test_status_predicates() {
        assert!(Status::Running.is_running());
        assert!(!Status::Stopped.is_running());
        assert!(Status::Stopped.is_stopped());
        assert!(Status::Running.is_healthy());
        assert!(Status::Broken.is_unhealthy());
    }
}
