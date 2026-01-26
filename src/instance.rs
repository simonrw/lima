//! Safe, idiomatic Rust wrappers for Lima instances.

use libc::c_int;
use std::ffi::{CStr, CString};
use std::path::PathBuf;
use std::ptr;

use crate::error::{Error, Result};
use crate::status::Status;
use crate::sys;

/// Information about a Lima instance.
#[derive(Debug, Clone)]
pub struct InstanceInfo {
    /// The name of the instance
    pub name: String,
    /// The current status as a string
    pub status: String,
    /// Number of CPUs allocated to the instance
    pub cpus: i32,
    /// Memory size in bytes
    pub memory: i64,
    /// Disk size in bytes
    pub disk: i64,
    /// SSH local port number
    pub ssh_local_port: i32,
}

/// A handle to a Lima instance.
///
/// This type provides safe access to Lima instances through the C API.
/// The instance handle is automatically freed when this object is dropped.
///
/// # Examples
///
/// ```no_run
/// use lima::{Instance, Result};
///
/// fn main() -> Result<()> {
///     // Create a new instance
///     let instance = Instance::new("my-instance", b"{}")?;
///
///     // Start the instance
///     instance.start()?;
///
///     // Check status
///     println!("Instance status: {}", instance.status());
///
///     // Stop the instance
///     instance.stop(false)?;
///
///     Ok(())
/// }
/// ```
pub struct Instance {
    handle: c_int,
}

impl Instance {
    /// Creates a new Lima instance with the given name and configuration.
    ///
    /// # Arguments
    /// * `name` - The name for the new instance
    /// * `config` - Configuration data as bytes
    ///
    /// # Returns
    /// A new `Instance` on success, or an error if creation fails.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use lima::Instance;
    ///
    /// let config = br#"{"cpus": 2, "memory": "2GiB"}"#;
    /// let instance = Instance::new("my-vm", config)?;
    /// # Ok::<(), lima::Error>(())
    /// ```
    pub fn new(name: &str, config: &[u8]) -> Result<Self> {
        crate::init::ensure_initialized();

        let c_name = CString::new(name)?;
        let config_ptr = config.as_ptr() as *const i8;
        let config_len = config.len() as c_int;

        let handle = unsafe { sys::LimaNew(c_name.as_ptr(), config_ptr, config_len) };

        if handle < 0 {
            let error_msg = Self::get_last_error(0);
            return Err(Error::from_code(handle, error_msg));
        }

        Ok(Instance { handle })
    }

    /// Creates a new instance from a template name.
    ///
    /// # Arguments
    /// * `template_name` - The name of the template to use
    ///
    /// # Returns
    /// A new `Instance` on success, or an error if creation fails.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use lima::Instance;
    ///
    /// let instance = Instance::from_template("default")?;
    /// # Ok::<(), lima::Error>(())
    /// ```
    pub fn from_template(template_name: &str) -> Result<Self> {
        crate::init::ensure_initialized();

        let c_template = CString::new(template_name)?;

        // Get the discovered template path and pass it to Go
        let template_path = crate::init::get_template_path();
        let handle = if let Some(path) = template_path {
            let c_path = CString::new(path)?;
            unsafe { sys::LimaNewFromTemplateWithPath(c_template.as_ptr(), c_path.as_ptr()) }
        } else {
            // No template path discovered (user set LIMA_TEMPLATES_PATH), use default function
            unsafe { sys::LimaNewFromTemplate(c_template.as_ptr()) }
        };

        if handle < 0 {
            let error_msg = Self::get_last_error(0);
            return Err(Error::from_code(handle, error_msg));
        }

        Ok(Instance { handle })
    }

    /// Opens an existing Lima instance by name.
    ///
    /// # Arguments
    /// * `name` - The name of the instance to open
    ///
    /// # Returns
    /// An `Instance` handle on success, or an error if the instance is not found.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use lima::Instance;
    ///
    /// let instance = Instance::inspect("my-vm")?;
    /// println!("Found instance: {}", instance.name()?);
    /// # Ok::<(), lima::Error>(())
    /// ```
    pub fn inspect(name: &str) -> Result<Self> {
        crate::init::ensure_initialized();

        let c_name = CString::new(name)?;
        let handle = unsafe { sys::LimaInspect(c_name.as_ptr()) };

        if handle < 0 {
            let error_msg = Self::get_last_error(0);
            return Err(Error::from_code(handle, error_msg));
        }

        Ok(Instance { handle })
    }

    /// Lists all Lima instances.
    ///
    /// # Returns
    /// A vector of instance names.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use lima::Instance;
    ///
    /// let instances = Instance::list()?;
    /// for name in instances {
    ///     println!("Instance: {}", name);
    /// }
    /// # Ok::<(), lima::Error>(())
    /// ```
    pub fn list() -> Result<Vec<String>> {
        crate::init::ensure_initialized();

        let list_ptr = unsafe { sys::LimaList() };
        if list_ptr.is_null() {
            let error_msg = Self::get_last_error(0);
            return Err(Error::Internal(
                error_msg.unwrap_or_else(|| "failed to list instances".to_string()),
            ));
        }

        let mut names = Vec::new();
        let mut i = 0;

        unsafe {
            loop {
                let str_ptr = *list_ptr.offset(i);
                if str_ptr.is_null() {
                    break;
                }

                let c_str = CStr::from_ptr(str_ptr);
                let name = c_str.to_str()?.to_string();
                names.push(name);
                i += 1;
            }

            sys::LimaFreeList(list_ptr);
        }

        Ok(names)
    }

    /// Prepares the instance for starting.
    ///
    /// # Returns
    /// `Ok(())` on success, or an error if preparation fails.
    pub fn prepare(&self) -> Result<()> {
        let result = unsafe { sys::LimaPrepare(self.handle) };

        if !Error::is_ok(result) {
            let error_msg = Self::get_last_error(self.handle);
            return Err(Error::from_code(result, error_msg));
        }

        Ok(())
    }

    /// Starts the instance.
    ///
    /// # Returns
    /// `Ok(())` on success, or an error if starting fails.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use lima::Instance;
    ///
    /// let instance = Instance::inspect("my-vm")?;
    /// instance.start()?;
    /// # Ok::<(), lima::Error>(())
    /// ```
    pub fn start(&self) -> Result<()> {
        let result = unsafe { sys::LimaStart(self.handle) };

        if !Error::is_ok(result) {
            let error_msg = Self::get_last_error(self.handle);
            return Err(Error::from_code(result, error_msg));
        }

        Ok(())
    }

    /// Starts the instance with a custom guest agent binary path.
    ///
    /// This is useful when running from a non-standard location where Lima
    /// cannot automatically find the guest agent binaries.
    ///
    /// # Arguments
    /// * `guest_agent_path` - Path to the guest agent binary (e.g., `/opt/homebrew/share/lima/lima-guestagent.Linux-aarch64.gz`)
    ///
    /// # Returns
    /// `Ok(())` on success, or an error if starting fails.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use lima::Instance;
    ///
    /// let instance = Instance::inspect("my-vm")?;
    /// instance.start_with_guest_agent("/opt/homebrew/share/lima/lima-guestagent.Linux-aarch64.gz")?;
    /// # Ok::<(), lima::Error>(())
    /// ```
    pub fn start_with_guest_agent(&self, guest_agent_path: impl AsRef<str>) -> Result<()> {
        let c_path = CString::new(guest_agent_path.as_ref())?;
        let result = unsafe { sys::LimaStartWithGuestAgent(self.handle, c_path.as_ptr()) };

        if !Error::is_ok(result) {
            let error_msg = Self::get_last_error(self.handle);
            return Err(Error::from_code(result, error_msg));
        }

        Ok(())
    }

    /// Stops the instance gracefully.
    ///
    /// # Arguments
    /// * `force` - If true, forcibly stops the instance
    ///
    /// # Returns
    /// `Ok(())` on success, or an error if stopping fails.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use lima::Instance;
    ///
    /// let instance = Instance::inspect("my-vm")?;
    /// instance.stop(false)?;  // Graceful stop
    /// # Ok::<(), lima::Error>(())
    /// ```
    pub fn stop(&self, force: bool) -> Result<()> {
        let force_flag = if force { 1 } else { 0 };
        let result = unsafe { sys::LimaStop(self.handle, force_flag) };

        if !Error::is_ok(result) {
            let error_msg = Self::get_last_error(self.handle);
            return Err(Error::from_code(result, error_msg));
        }

        Ok(())
    }

    /// Gets the current status of the instance.
    ///
    /// # Returns
    /// The instance status.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use lima::Instance;
    ///
    /// let instance = Instance::inspect("my-vm")?;
    /// if instance.status().is_running() {
    ///     println!("Instance is running!");
    /// }
    /// # Ok::<(), lima::Error>(())
    /// ```
    pub fn status(&self) -> Status {
        let status = unsafe { sys::LimaGetStatus(self.handle) };
        Status::from(status)
    }

    /// Gets the instance name.
    ///
    /// # Returns
    /// The instance name as a string.
    pub fn name(&self) -> Result<String> {
        let c_str = unsafe { sys::LimaGetName(self.handle) };
        if c_str.is_null() {
            return Err(Error::InvalidHandle);
        }

        let name = unsafe {
            let name_str = CStr::from_ptr(c_str).to_str()?.to_string();
            sys::LimaFreeString(c_str);
            name_str
        };

        Ok(name)
    }

    /// Gets the SSH local port for the instance.
    ///
    /// # Returns
    /// The SSH port number, or 0 if unavailable.
    pub fn ssh_port(&self) -> u16 {
        let port = unsafe { sys::LimaGetSSHPort(self.handle) };
        port as u16
    }

    /// Gets detailed information about the instance.
    ///
    /// # Returns
    /// An `InstanceInfo` struct containing instance details.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use lima::Instance;
    ///
    /// let instance = Instance::inspect("my-vm")?;
    /// let info = instance.info()?;
    /// println!("CPUs: {}, Memory: {} bytes", info.cpus, info.memory);
    /// # Ok::<(), lima::Error>(())
    /// ```
    pub fn info(&self) -> Result<InstanceInfo> {
        let mut c_info = sys::LimaInstanceInfo {
            name: ptr::null_mut(),
            status: ptr::null_mut(),
            cpus: 0,
            memory: 0,
            disk: 0,
            ssh_local_port: 0,
        };

        let result = unsafe { sys::LimaGetInfo(self.handle, &mut c_info) };

        if !Error::is_ok(result) {
            let error_msg = Self::get_last_error(self.handle);
            return Err(Error::from_code(result, error_msg));
        }

        let info = unsafe {
            let name = if !c_info.name.is_null() {
                CStr::from_ptr(c_info.name).to_str()?.to_string()
            } else {
                String::new()
            };

            let status = if !c_info.status.is_null() {
                CStr::from_ptr(c_info.status).to_str()?.to_string()
            } else {
                String::new()
            };

            let info = InstanceInfo {
                name,
                status,
                cpus: c_info.cpus,
                memory: c_info.memory,
                disk: c_info.disk,
                ssh_local_port: c_info.ssh_local_port,
            };

            sys::LimaFreeInfo(&mut c_info);
            info
        };

        Ok(info)
    }

    /// Refreshes the instance status by re-inspecting it.
    ///
    /// # Returns
    /// `Ok(())` on success, or an error if refresh fails.
    pub fn refresh(&self) -> Result<()> {
        let result = unsafe { sys::LimaRefresh(self.handle) };

        if !Error::is_ok(result) {
            let error_msg = Self::get_last_error(self.handle);
            return Err(Error::from_code(result, error_msg));
        }

        Ok(())
    }

    /// Helper function to get the last error message for a handle.
    fn get_last_error(handle: c_int) -> Option<String> {
        let c_str = unsafe { sys::LimaGetLastError(handle) };
        if c_str.is_null() {
            return None;
        }

        unsafe {
            let error_str = CStr::from_ptr(c_str).to_str().ok()?.to_string();
            sys::LimaFreeString(c_str);
            Some(error_str)
        }
    }
}

impl Drop for Instance {
    fn drop(&mut self) {
        unsafe {
            sys::LimaFree(self.handle);
        }
    }
}

// Instance is Send because the underlying C API is thread-safe (uses mutexes)
unsafe impl Send for Instance {}

// Instance is Sync because all operations go through the thread-safe C API
unsafe impl Sync for Instance {}

/// Finds the guest agent binary for the given OS and architecture.
///
/// This searches standard installation paths for the guest agent binary.
/// The binary name follows the pattern `lima-guestagent.{OS}-{arch}` or
/// `lima-guestagent.{OS}-{arch}.gz`.
///
/// # Arguments
/// * `os` - The target OS (e.g., "Linux")
/// * `arch` - The target architecture (e.g., "aarch64", "x86_64")
///
/// # Returns
/// The path to the guest agent binary if found, or `None` if not found.
///
/// # Examples
///
/// ```no_run
/// use lima::find_guest_agent;
///
/// if let Some(path) = find_guest_agent("Linux", "aarch64") {
///     println!("Found guest agent at: {}", path.display());
/// }
/// ```
pub fn find_guest_agent(os: &str, arch: &str) -> Option<PathBuf> {
    let standard_paths = [
        "/opt/homebrew/share/lima", // Homebrew on Apple Silicon
        "/usr/local/share/lima",    // Homebrew on Intel Macs, standard Linux
        "/usr/share/lima",          // Some Linux distributions
    ];

    let basename = format!("lima-guestagent.{}-{}", os, arch);
    let compressed = format!("{}.gz", basename);

    for dir in &standard_paths {
        // Check for compressed version first (preferred)
        let compressed_path = PathBuf::from(dir).join(&compressed);
        if compressed_path.exists() {
            return Some(compressed_path);
        }

        // Check for uncompressed version
        let uncompressed_path = PathBuf::from(dir).join(&basename);
        if uncompressed_path.exists() {
            return Some(uncompressed_path);
        }
    }

    None
}
