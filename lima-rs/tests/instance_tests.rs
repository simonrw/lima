//! Integration tests for Instance API
//!
//! These tests use the mock implementation to test the safe wrapper
//! without requiring the actual C library.

use lima::{Error, Instance, Result, Status};

#[test]
fn test_list_instances() -> Result<()> {
    let instances = Instance::list()?;
    assert!(!instances.is_empty());
    assert!(instances.contains(&"default".to_string()));
    assert!(instances.contains(&"test".to_string()));
    Ok(())
}

#[test]
fn test_inspect_existing_instance() -> Result<()> {
    let instance = Instance::inspect("default")?;
    let name = instance.name()?;
    assert_eq!(name, "default");
    Ok(())
}

#[test]
fn test_inspect_nonexistent_instance() {
    let result = Instance::inspect("nonexistent");
    assert!(result.is_err());
    match result {
        Err(Error::NotFound(_)) => {} // Expected
        _ => panic!("Expected NotFound error"),
    }
}

#[test]
fn test_create_new_instance() -> Result<()> {
    let config = br#"{"cpus": 2, "memory": "2GiB"}"#;
    let instance = Instance::new("new-test-instance", config)?;

    let name = instance.name()?;
    assert_eq!(name, "new-test-instance");

    let status = instance.status();
    assert_eq!(status, Status::Stopped);

    Ok(())
}

#[test]
fn test_create_from_template() -> Result<()> {
    let instance = Instance::from_template("default")?;
    let name = instance.name()?;
    assert!(name.contains("default"));
    Ok(())
}

#[test]
fn test_start_stop_instance() -> Result<()> {
    let instance = Instance::inspect("default")?;

    // Initially stopped
    assert_eq!(instance.status(), Status::Stopped);

    // Start the instance
    instance.start()?;
    assert_eq!(instance.status(), Status::Running);
    assert!(instance.status().is_running());

    // Stop the instance
    instance.stop(false)?;
    assert_eq!(instance.status(), Status::Stopped);
    assert!(instance.status().is_stopped());

    Ok(())
}

#[test]
fn test_force_stop_instance() -> Result<()> {
    let instance = Instance::inspect("default")?;

    // Start then force stop
    instance.start()?;
    instance.stop(true)?; // Force stop
    assert_eq!(instance.status(), Status::Stopped);

    Ok(())
}

#[test]
fn test_get_instance_info() -> Result<()> {
    let instance = Instance::inspect("default")?;
    let info = instance.info()?;

    assert_eq!(info.name, "default");
    assert!(info.cpus > 0);
    assert!(info.memory > 0);
    assert!(info.disk > 0);
    assert!(info.ssh_local_port > 0);

    Ok(())
}

#[test]
fn test_get_ssh_port() -> Result<()> {
    let instance = Instance::inspect("default")?;
    let port = instance.ssh_port();
    assert!(port > 0);
    // port is u16, so it's always valid (0..=65535)
    Ok(())
}

#[test]
fn test_refresh_instance() -> Result<()> {
    let instance = Instance::inspect("default")?;
    instance.refresh()?;
    // Should succeed without error
    Ok(())
}

#[test]
fn test_prepare_instance() -> Result<()> {
    let instance = Instance::inspect("default")?;
    instance.prepare()?;
    // Should succeed without error
    Ok(())
}

#[test]
fn test_instance_status_predicates() -> Result<()> {
    let instance = Instance::inspect("default")?;

    // Check stopped status
    assert!(instance.status().is_stopped());
    assert!(!instance.status().is_running());
    assert!(instance.status().is_healthy());
    assert!(!instance.status().is_unhealthy());

    // Start and check running status
    instance.start()?;
    assert!(instance.status().is_running());
    assert!(!instance.status().is_stopped());
    assert!(instance.status().is_healthy());

    Ok(())
}

#[test]
fn test_multiple_instances() -> Result<()> {
    let instance1 = Instance::inspect("default")?;
    let instance2 = Instance::inspect("test")?;

    let name1 = instance1.name()?;
    let name2 = instance2.name()?;

    assert_eq!(name1, "default");
    assert_eq!(name2, "test");
    assert_ne!(name1, name2);

    Ok(())
}

#[test]
fn test_instance_lifecycle() -> Result<()> {
    // Create instance
    let config = br#"{"cpus": 4}"#;
    let instance = Instance::new("lifecycle-test", config)?;

    // Verify initial state
    assert_eq!(instance.status(), Status::Stopped);

    // Prepare
    instance.prepare()?;

    // Start
    instance.start()?;
    assert_eq!(instance.status(), Status::Running);

    // Get info while running
    let info = instance.info()?;
    assert_eq!(info.name, "lifecycle-test");

    // Refresh
    instance.refresh()?;

    // Stop
    instance.stop(false)?;
    assert_eq!(instance.status(), Status::Stopped);

    // Instance is automatically freed when dropped
    Ok(())
}

#[test]
fn test_error_display() {
    let err = Error::InvalidHandle;
    assert_eq!(err.to_string(), "invalid instance handle");

    let err = Error::NotFound("test".to_string());
    assert!(err.to_string().contains("test"));

    let err = Error::StartFailed("some reason".to_string());
    assert!(err.to_string().contains("some reason"));
}

#[test]
fn test_status_display() {
    assert_eq!(Status::Running.to_string(), "Running");
    assert_eq!(Status::Stopped.to_string(), "Stopped");
    assert_eq!(Status::Broken.to_string(), "Broken");
    assert_eq!(Status::Installing.to_string(), "Installing");
    assert_eq!(Status::Uninitialized.to_string(), "Uninitialized");
    assert_eq!(Status::Unknown.to_string(), "Unknown");
}

#[test]
fn test_status_from_sys_status() {
    use lima::Status;

    // Test conversion from sys status types
    assert_eq!(Status::Running.is_running(), true);
    assert_eq!(Status::Stopped.is_stopped(), true);
    assert_eq!(Status::Broken.is_unhealthy(), true);
}
