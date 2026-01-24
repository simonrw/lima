//! Tests for error handling and edge cases

use lima::{Error, Instance, Result};

#[test]
fn test_error_types() {
    // Test each error variant
    let errors = vec![
        Error::InvalidHandle,
        Error::FailedToCreate("test".into()),
        Error::NotFound("test".into()),
        Error::StartFailed("test".into()),
        Error::StopFailed("test".into()),
        Error::InvalidName("test".into()),
        Error::Internal("test".into()),
        Error::Unknown(-999),
    ];

    for err in errors {
        // Ensure errors can be displayed
        let _s = format!("{}", err);
        let _d = format!("{:?}", err);
    }
}

#[test]
fn test_error_from_nul_error() {
    // Test that NulError converts to Error
    use std::ffi::CString;

    let result = CString::new("test\0with\0nulls");
    assert!(result.is_err());

    // This demonstrates the From implementation
    let _: Result<()> = result.map(|_| ()).map_err(Error::from);
}

#[test]
fn test_not_found_error() {
    let result = Instance::inspect("definitely-does-not-exist");

    assert!(result.is_err());

    if let Err(e) = result {
        match e {
            Error::NotFound(msg) => {
                assert!(!msg.is_empty());
            }
            other => panic!("Expected NotFound error, got: {:?}", other),
        }
    }
}

#[test]
fn test_result_type_alias() {
    // Verify Result type alias works correctly
    fn returns_result() -> Result<i32> {
        Ok(42)
    }

    fn returns_error() -> Result<i32> {
        Err(Error::InvalidHandle)
    }

    assert_eq!(returns_result().unwrap(), 42);
    assert!(returns_error().is_err());
}

#[test]
fn test_error_chain() {
    // Test that errors can be chained
    fn inner() -> Result<()> {
        Instance::inspect("nonexistent")?;
        Ok(())
    }

    fn outer() -> Result<()> {
        inner()?;
        Ok(())
    }

    let result = outer();
    assert!(result.is_err());
}

#[test]
fn test_error_propagation() {
    fn create_and_start(name: &str) -> Result<()> {
        let instance = Instance::inspect(name)?;
        instance.start()?;
        Ok(())
    }

    // Should work for existing instance
    let result = create_and_start("default");
    assert!(result.is_ok());

    // Should fail for non-existent instance
    let result = create_and_start("does-not-exist");
    assert!(result.is_err());
}

#[test]
fn test_multiple_operations_with_error_handling() -> Result<()> {
    let instance = Instance::inspect("default")?;

    // Multiple operations that should all succeed
    instance.prepare()?;
    instance.start()?;
    let _ = instance.info()?;
    instance.refresh()?;
    instance.stop(false)?;

    Ok(())
}

#[test]
fn test_instance_name_with_special_characters() -> Result<()> {
    // Test creating instances with various name formats
    let names = vec![
        "simple",
        "with-dashes",
        "with_underscores",
        "MixedCase",
        "with123numbers",
    ];

    for name in names {
        let result = Instance::new(name, b"{}");
        assert!(result.is_ok(), "Failed to create instance: {}", name);
    }

    Ok(())
}

#[test]
fn test_concurrent_instance_access() -> Result<()> {
    use std::sync::Arc;
    use std::thread;

    let instance = Arc::new(Instance::inspect("default")?);

    let handles: Vec<_> = (0..5)
        .map(|i| {
            let inst = Arc::clone(&instance);
            thread::spawn(move || {
                // Each thread reads instance info
                let name = inst.name().unwrap();
                let status = inst.status();
                let port = inst.ssh_port();

                assert_eq!(name, "default");
                assert!(status.is_stopped());
                assert!(port > 0);

                i
            })
        })
        .collect();

    for handle in handles {
        handle.join().unwrap();
    }

    Ok(())
}

#[test]
fn test_instance_drop_cleanup() {
    // Create instance in inner scope
    {
        let _instance = Instance::inspect("default").unwrap();
        // Instance should be automatically cleaned up when dropped
    }

    // Create another instance with same name - should work
    let _instance2 = Instance::inspect("default").unwrap();
}

#[test]
fn test_empty_config() -> Result<()> {
    let instance = Instance::new("empty-config-test", b"")?;
    let _name = instance.name()?;
    Ok(())
}

#[test]
fn test_large_config() -> Result<()> {
    let config = vec![b'{'; 10000];
    let config = [&config[..], b"}"].concat();

    // Should handle large configs without issue
    let _instance = Instance::new("large-config-test", &config)?;
    Ok(())
}

#[test]
fn test_list_instances_consistency() -> Result<()> {
    // List instances multiple times
    let list1 = Instance::list()?;
    let list2 = Instance::list()?;

    // Should return consistent results
    assert_eq!(list1.len(), list2.len());
    assert_eq!(list1, list2);

    Ok(())
}

#[test]
fn test_status_equality() {
    use lima::Status;

    assert_eq!(Status::Running, Status::Running);
    assert_ne!(Status::Running, Status::Stopped);
    assert_eq!(Status::Stopped, Status::Stopped);
}

#[test]
fn test_instance_info_fields() -> Result<()> {
    let instance = Instance::inspect("default")?;
    let info = instance.info()?;

    // Verify all fields are populated
    assert!(!info.name.is_empty());
    assert!(!info.status.is_empty());
    assert!(info.cpus >= 0);
    assert!(info.memory >= 0);
    assert!(info.disk >= 0);
    assert!(info.ssh_local_port >= 0);

    Ok(())
}
