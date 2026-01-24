# Lima Rust Bindings

Safe, idiomatic Rust bindings for [Lima](https://github.com/lima-vm/lima) - Linux virtual machines on macOS with automatic file sharing and port forwarding.

## Features

- **Type-safe API**: Wraps the C API with Rust's type system for compile-time safety
- **Automatic memory management**: RAII pattern ensures resources are properly freed
- **Comprehensive error handling**: All errors are captured in typed `Result` types
- **Thread-safe**: `Send` + `Sync` implementations for safe concurrent usage
- **Well-documented**: Extensive documentation with examples
- **Zero-cost abstractions**: No runtime overhead compared to C API

## Prerequisites

Before using these bindings, you need to build the Lima C static library:

```bash
cd /path/to/lima
make c-archive
```

This will generate `liblima.a` and `liblima.h` in the Lima root directory.

## Building

The Rust bindings are located in the `lima-rs/` directory:

```bash
cd lima-rs
cargo build
```

To run the examples:

```bash
cargo run --example basic
```

## Usage

Add this to your `Cargo.toml`:

```toml
[dependencies]
lima = { path = "../lima-rs" }
```

### Quick Example

```rust
use lima::{Instance, Result};

fn main() -> Result<()> {
    // List all instances
    let instances = Instance::list()?;
    println!("Found {} instances", instances.len());

    // Open an existing instance
    let instance = Instance::inspect("default")?;

    // Start the instance
    instance.start()?;

    // Check status
    println!("Status: {}", instance.status());

    // Get detailed information
    let info = instance.info()?;
    println!("CPUs: {}, Memory: {} GB",
        info.cpus,
        info.memory / 1_073_741_824
    );

    // Stop gracefully
    instance.stop(false)?;

    Ok(())
}
```

## API Overview

### Creating Instances

```rust
// Create from a template
let instance = Instance::from_template("default")?;

// Create with custom configuration
let config = br#"{"cpus": 4, "memory": "4GiB"}"#;
let instance = Instance::new("my-vm", config)?;
```

### Managing Instance Lifecycle

```rust
let instance = Instance::inspect("my-vm")?;

// Start the instance
instance.start()?;

// Stop gracefully
instance.stop(false)?;

// Force stop
instance.stop(true)?;

// Refresh status
instance.refresh()?;
```

### Querying Instance Information

```rust
let instance = Instance::inspect("my-vm")?;

// Get status
let status = instance.status();
println!("Running: {}", status.is_running());

// Get basic info
let name = instance.name()?;
let ssh_port = instance.ssh_port();

// Get detailed info
let info = instance.info()?;
println!("CPUs: {}", info.cpus);
println!("Memory: {} bytes", info.memory);
println!("Disk: {} bytes", info.disk);
```

### Listing Instances

```rust
let instances = Instance::list()?;
for name in instances {
    println!("Instance: {}", name);
}
```

## Error Handling

All fallible operations return `Result<T, Error>`:

```rust
use lima::{Instance, Error};

match Instance::inspect("nonexistent") {
    Ok(instance) => {
        println!("Found instance");
    }
    Err(Error::NotFound(msg)) => {
        println!("Not found: {}", msg);
    }
    Err(e) => {
        eprintln!("Error: {}", e);
    }
}
```

### Error Types

- `InvalidHandle` - Invalid instance handle
- `FailedToCreate(String)` - Failed to create instance
- `NotFound(String)` - Instance not found
- `StartFailed(String)` - Failed to start instance
- `StopFailed(String)` - Failed to stop instance
- `InvalidName(String)` - Invalid instance name
- `Internal(String)` - Internal Lima error
- `Unknown(i32)` - Unknown error code

## Status Types

The `Status` enum represents the instance state:

- `Unknown` - Status is unknown
- `Uninitialized` - Not yet initialized
- `Installing` - Currently being installed
- `Broken` - In a broken state
- `Stopped` - Stopped
- `Running` - Running

Helper methods:
- `is_running()` - Returns true if running
- `is_stopped()` - Returns true if stopped
- `is_healthy()` - Returns true if running or stopped
- `is_unhealthy()` - Returns true if broken or unknown

## Thread Safety

`Instance` is both `Send` and `Sync`, allowing safe usage across threads:

```rust
use std::thread;

let instance = Instance::inspect("my-vm")?;

// Clone the instance for use in another thread
let instance_clone = Instance::inspect("my-vm")?;
thread::spawn(move || {
    println!("Status: {}", instance_clone.status());
});

println!("SSH Port: {}", instance.ssh_port());
```

The underlying C API uses mutexes for thread safety.

## Memory Management

All memory is automatically managed:

- Instance handles are freed when `Instance` is dropped
- C strings are properly allocated and freed
- No manual cleanup required

The Rust bindings ensure:
- No memory leaks
- No use-after-free bugs
- No double-free errors

## Architecture

The bindings are organized into several modules:

- `sys` - Unsafe FFI bindings to C API
- `error` - Error types and conversion
- `status` - Status enum and helpers
- `instance` - Safe wrapper around Lima instances
- `lib` - Public API re-exports

## Safety

The safe API (in `instance.rs`) carefully wraps the unsafe C API:

1. **Null pointer checks**: All C pointers are checked before dereferencing
2. **Error handling**: All error codes are converted to typed Rust errors
3. **Memory safety**: RAII ensures proper cleanup
4. **String safety**: C strings are converted to Rust strings with UTF-8 validation

The `sys` module contains the raw FFI bindings and is marked `unsafe`. All unsafe code is carefully reviewed and wrapped in safe abstractions.

## Development

### Running Tests

```bash
cargo test
```

### Building Documentation

```bash
cargo doc --open
```

### Linting

```bash
cargo clippy
```

## License

Apache-2.0 (same as Lima)

## Contributing

Contributions are welcome! Please ensure:

1. All public APIs are documented
2. Examples demonstrate new features
3. Tests pass
4. Code is formatted with `cargo fmt`
5. No clippy warnings

## See Also

- [Lima GitHub Repository](https://github.com/lima-vm/lima)
- [Lima Documentation](https://lima-vm.io/)
