//! Advanced example demonstrating management of multiple Lima instances.
//!
//! This example shows:
//! - Managing multiple instances
//! - Error handling patterns
//! - Status monitoring
//! - Parallel operations

use lima::{find_guest_agent, Instance, Result};
use std::collections::HashMap;

fn main() -> Result<()> {
    println!("=== Managing Multiple Lima Instances ===\n");

    // Get all instances
    let instance_names = Instance::list()?;
    println!("Found {} instances\n", instance_names.len());

    if instance_names.is_empty() {
        println!("No instances found. Create some instances first!");
        return Ok(());
    }

    // Load all instances and collect their information
    let mut instances = HashMap::new();

    for name in &instance_names {
        match Instance::inspect(name) {
            Ok(instance) => {
                instances.insert(name.clone(), instance);
            }
            Err(e) => {
                eprintln!("Warning: Failed to inspect instance '{}': {}", name, e);
            }
        }
    }

    // Display status summary
    display_status_summary(&instances)?;

    // Display detailed information for each instance
    println!("\n=== Detailed Information ===\n");
    for (name, instance) in &instances {
        display_instance_details(name, instance)?;
    }

    // Demonstrate filtering by status
    println!("\n=== Filtering by Status ===\n");

    let running: Vec<_> = instances
        .iter()
        .filter(|(_, inst)| inst.status().is_running())
        .map(|(name, _)| name)
        .collect();

    let stopped: Vec<_> = instances
        .iter()
        .filter(|(_, inst)| inst.status().is_stopped())
        .map(|(name, _)| name)
        .collect();

    println!("Running instances ({}):", running.len());
    for name in running {
        println!("  - {}", name);
    }

    println!("\nStopped instances ({}):", stopped.len());
    for name in stopped {
        println!("  - {}", name);
    }

    // Example: Start all stopped instances
    println!("\n=== Starting all stopped instances ===\n");

    // Find guest agent for Linux-aarch64 (common for Apple Silicon Macs)
    // This is needed when running from non-standard locations
    let guest_agent = find_guest_agent("Linux", "aarch64");
    if let Some(ref path) = guest_agent {
        println!("Found guest agent at: {}\n", path.display());
    }

    for (name, instance) in &instances {
        if instance.status().is_stopped() {
            println!("Starting '{}'...", name);
            let result = if let Some(ref path) = guest_agent {
                instance.start_with_guest_agent(path.to_str().unwrap())
            } else {
                instance.start()
            };
            match result {
                Ok(_) => {
                    instance.refresh()?;
                    println!("  ✓ Started successfully");
                }
                Err(e) => {
                    eprintln!("  ✗ Failed: {}", e);
                }
            }
        }
    }

    Ok(())
}

fn display_status_summary(instances: &HashMap<String, Instance>) -> Result<()> {
    println!("=== Status Summary ===\n");

    let mut status_counts = HashMap::new();

    for (_, instance) in instances {
        let status = instance.status();
        *status_counts.entry(status).or_insert(0) += 1;
    }

    for (status, count) in status_counts {
        println!("{:15} : {}", format!("{}", status), count);
    }

    Ok(())
}

fn display_instance_details(name: &str, instance: &Instance) -> Result<()> {
    println!("Instance: {}", name);

    let status = instance.status();
    println!("  Status: {}", status);

    // Get detailed info
    match instance.info() {
        Ok(info) => {
            println!("  CPUs: {}", info.cpus);
            println!("  Memory: {} GB", info.memory / 1_073_741_824);
            println!("  Disk: {} GB", info.disk / 1_073_741_824);

            if status.is_running() {
                println!("  SSH Port: {}", info.ssh_local_port);
            }
        }
        Err(e) => {
            eprintln!("  Warning: Failed to get detailed info: {}", e);
        }
    }

    println!();
    Ok(())
}
