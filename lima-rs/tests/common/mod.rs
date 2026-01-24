//! Common test utilities and helpers
//!
//! This module provides utilities for testing the Lima bindings.

/// Test helper to verify instance operations
pub fn verify_instance_operations<F>(name: &str, operations: F)
where
    F: FnOnce(&lima::Instance) -> lima::Result<()>,
{
    let instance = lima::Instance::inspect(name)
        .unwrap_or_else(|_| panic!("Failed to inspect instance: {}", name));

    operations(&instance).expect("Operations failed");
}

/// Create a test instance with default configuration
pub fn create_test_instance(name: &str) -> lima::Result<lima::Instance> {
    let config = br#"{"cpus": 2, "memory": "2GiB", "disk": "100GiB"}"#;
    lima::Instance::new(name, config)
}

/// Verify instance status matches expected
pub fn assert_status(instance: &lima::Instance, expected: lima::Status) {
    assert_eq!(
        instance.status(),
        expected,
        "Instance status mismatch"
    );
}

/// Test fixture for instance lifecycle
pub struct InstanceFixture {
    instance: lima::Instance,
}

impl InstanceFixture {
    /// Create a new test fixture
    pub fn new(name: &str) -> lima::Result<Self> {
        let instance = lima::Instance::inspect(name)?;
        Ok(InstanceFixture { instance })
    }

    /// Get reference to the instance
    pub fn instance(&self) -> &lima::Instance {
        &self.instance
    }

    /// Start the instance and verify it's running
    pub fn start_and_verify(&self) -> lima::Result<()> {
        self.instance.start()?;
        assert!(self.instance.status().is_running());
        Ok(())
    }

    /// Stop the instance and verify it's stopped
    pub fn stop_and_verify(&self, force: bool) -> lima::Result<()> {
        self.instance.stop(force)?;
        assert!(self.instance.status().is_stopped());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_verify_instance_operations() {
        verify_instance_operations("default", |instance| {
            let _ = instance.name()?;
            let _ = instance.status();
            Ok(())
        });
    }

    #[test]
    fn test_create_test_instance() {
        let instance = create_test_instance("test-instance").unwrap();
        assert_eq!(instance.name().unwrap(), "test-instance");
    }

    #[test]
    fn test_instance_fixture() -> lima::Result<()> {
        let fixture = InstanceFixture::new("default")?;
        let instance = fixture.instance();
        assert_eq!(instance.name()?, "default");
        Ok(())
    }

    #[test]
    fn test_instance_fixture_lifecycle() -> lima::Result<()> {
        let fixture = InstanceFixture::new("default")?;
        fixture.start_and_verify()?;
        fixture.stop_and_verify(false)?;
        Ok(())
    }
}
