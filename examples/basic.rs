//! Basic example demonstrating Lima Rust bindings usage.
//!
//! This example shows how to:
//! - List existing instances
//! - Create a new instance
//! - Start and stop instances
//! - Query instance status and information

use std::path::Path;

use lima::{find_guest_agent, Error, Instance, Result, Status};

fn main() -> Result<()> {
    println!("=== Lima Rust Bindings Example ===\n");

    // List all existing instances
    println!("Listing all instances:");
    match Instance::list() {
        Ok(instances) => {
            if instances.is_empty() {
                println!("  No instances found");
            } else {
                for name in &instances {
                    println!("  - {}", name);
                }
            }
            println!();
        }
        Err(e) => {
            eprintln!("Failed to list instances: {}", e);
        }
    }

    // Try to inspect an existing instance
    let instance_name = "default";
    println!("Inspecting instance '{}':", instance_name);

    // Find guest agent for Linux-aarch64 (common for Apple Silicon Macs)
    // This is needed when running from non-standard locations
    let guest_agent = find_guest_agent("Linux", "aarch64");
    let Some(path) = guest_agent else {
        return Err(Error::Internal("Failed to find guest agent".to_string()));
    };

    println!("Found guest agent at: {}\n", path.display());

    match Instance::inspect(instance_name) {
        Ok(instance) => {
            demonstrate_instance_operations(&instance, &path)?;
        }
        Err(e) => {
            println!("  Instance not found: {}", e);
            println!("  Creating a new instance from template...\n");

            // Create a new instance from template
            match Instance::from_template("default") {
                Ok(instance) => {
                    println!("  Instance created successfully!");
                    demonstrate_instance_operations(&instance, &path)?;
                }
                Err(e) => {
                    eprintln!("  Failed to create instance: {}", e);
                }
            }
        }
    }

    Ok(())
}

fn demonstrate_instance_operations(instance: &Instance, guest_agent_path: &Path) -> Result<()> {
    // Get basic information
    let name = instance.name()?;
    let status = instance.status();
    let ssh_port = instance.ssh_port();

    println!("  Name: {}", name);
    println!("  Status: {}", status);
    println!("  SSH Port: {}", ssh_port);

    // Get detailed information
    match instance.info() {
        Ok(info) => {
            println!("\nDetailed Information:");
            println!("  CPUs: {}", info.cpus);
            println!("  Memory: {} GB", info.memory / 1_073_741_824);
            println!("  Disk: {} GB", info.disk / 1_073_741_824);
            println!("  SSH Port: {}", info.ssh_local_port);
        }
        Err(e) => {
            eprintln!("  Failed to get instance info: {}", e);
        }
    }

    // Demonstrate status checks
    println!("\nStatus Checks:");
    println!("  Is running: {}", status.is_running());
    println!("  Is stopped: {}", status.is_stopped());
    println!("  Is healthy: {}", status.is_healthy());

    // Demonstrate lifecycle operations
    // Note: Starting requires guest agent binaries to be installed
    // (e.g., via `brew install lima` or building with `make native`)
    match status {
        Status::Stopped => {
            println!("\n  Instance is stopped.");
            println!("  To start: ensure guest agent is installed (brew install lima)");

            // Uncomment to attempt starting:
            println!("  Starting...");
            match instance.start_with_guest_agent(guest_agent_path.display().to_string()) {
                Ok(_) => {
                    println!("  Instance started successfully!");
                    instance.refresh()?;
                    println!("  New status: {}", instance.status());
                }
                Err(e) => eprintln!("  Failed to start: {}", e),
            }
        }
        Status::Running => {
            println!("\n  Instance is running.");

            // Uncomment to demonstrate stopping:
            println!("  Stopping instance (gracefully)...");
            match instance.stop(false) {
                Ok(_) => println!("  Instance stopped successfully!"),
                Err(e) => eprintln!("  Failed to stop instance: {}", e),
            }
        }
        _ => {
            println!("\n  Instance is in state: {}", status);
        }
    }

    println!();
    Ok(())
}
