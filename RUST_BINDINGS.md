# Lima Rust Bindings

This document describes the Rust bindings for the Lima C API.

## Overview

The Rust bindings in this repository provide idiomatic Rust bindings for the Lima C API exported from `exports.go`. These bindings provide a safe, ergonomic interface to Lima functionality for Rust applications.

## Features

- **Type-safe API**: Leverages Rust's type system to prevent common errors
- **Memory safety**: Automatic resource management via RAII (Drop trait)
- **Comprehensive error handling**: All errors captured in typed `Result` types
- **Thread-safe**: Safe to use across multiple threads (Send + Sync)
- **Well-documented**: Extensive documentation with examples
- **Zero-cost abstractions**: No runtime overhead compared to C API

## Directory Structure

```
lima/
├── Cargo.toml              # Rust package configuration
├── build.rs                # Build script for linking
├── Makefile                # Development tasks (includes Rust targets)
├── README.md               # Project README
├── RUST_BINDINGS.md        # Rust bindings documentation (this file)
├── CONTRIBUTING.md         # Rust contributor guidelines
├── TESTING.md              # Rust testing documentation
├── src/
│   ├── lib.rs             # Public API and module docs
│   ├── sys.rs             # Unsafe FFI bindings
│   ├── error.rs           # Error types
│   ├── status.rs          # Status types
│   └── instance.rs        # Safe Instance wrapper
├── examples/
│   ├── basic.rs           # Basic usage example
│   └── manage_multiple.rs # Advanced example
└── tests/
    ├── common/
    │   └── mod.rs         # Shared test utilities
    ├── instance_tests.rs  # Instance API tests
    └── error_tests.rs     # Error handling tests
```

## Building

### Prerequisites

1. Build the Lima C static library:

```bash
make c-archive
```

This generates `liblima.a` and `liblima.h` in the repository root.

2. Build the Rust bindings:

```bash
cargo build
```

### Running Examples

```bash
cargo run --example basic
cargo run --example manage_multiple
```

## API Design

### Modules

- **sys**: Raw unsafe FFI bindings to C API
  - Directly mirrors C function signatures
  - Marked unsafe and requires careful usage
  - Should not be used directly by end users

- **error**: Error handling
  - `Error` enum with variants for each error type
  - `Result<T>` type alias for convenience
  - Error conversion from C error codes

- **status**: Instance status types
  - `Status` enum representing instance states
  - Helper methods (is_running, is_stopped, etc.)

- **instance**: Safe API wrapper
  - `Instance` struct providing safe access
  - `InstanceInfo` struct with instance details
  - All C memory management hidden from users

### Example Usage

```rust
use lima::{Instance, Result};

fn main() -> Result<()> {
    // List instances
    let instances = Instance::list()?;

    // Open existing instance
    let instance = Instance::inspect("default")?;

    // Start instance
    instance.start()?;

    // Get information
    let info = instance.info()?;
    println!("CPUs: {}", info.cpus);

    // Stop instance
    instance.stop(false)?;

    Ok(())
}
```

## Safety Guarantees

The safe API provides:

1. **No memory leaks**: All C allocations are properly freed
2. **No use-after-free**: Handles freed when Instance is dropped
3. **No double-free**: Each handle freed exactly once
4. **No null pointer dereferences**: All C pointers checked before use
5. **Valid UTF-8**: All strings validated during conversion

## Performance

The bindings use zero-cost abstractions:

- No heap allocations beyond what C API requires
- No reference counting or garbage collection
- Inline-friendly API design
- Direct calls to C functions (no overhead)

## Thread Safety

The `Instance` type is both `Send` and `Sync`:

- Safe to transfer between threads
- Safe to share references between threads
- C API uses mutexes for internal synchronization

## Testing

```bash
# Run tests
cargo test

# Check compilation
cargo check

# Run linter
cargo clippy

# Format code
cargo fmt
```

## Documentation

Generate and view documentation:

```bash
cargo doc --open --no-deps
```

## Integration

To use Lima bindings in your Rust project:

1. Add dependency to `Cargo.toml`:

```toml
[dependencies]
lima = { path = "../lima" }
```

2. Import and use:

```rust
use lima::{Instance, Result};

fn example() -> Result<()> {
    let instance = Instance::inspect("default")?;
    instance.start()?;
    Ok(())
}
```

## C API Coverage

All exported C functions are wrapped:

- ✅ LimaNew - Create instance
- ✅ LimaNewFromTemplate - Create from template
- ✅ LimaInspect - Open existing instance
- ✅ LimaList - List all instances
- ✅ LimaStart - Start instance
- ✅ LimaStop - Stop instance
- ✅ LimaPrepare - Prepare instance
- ✅ LimaRefresh - Refresh status
- ✅ LimaGetStatus - Get status enum
- ✅ LimaGetStatusString - Get status string
- ✅ LimaGetName - Get instance name
- ✅ LimaGetSSHPort - Get SSH port
- ✅ LimaGetInfo - Get detailed info
- ✅ LimaGetLastError - Get error message
- ✅ LimaFree - Free handle
- ✅ LimaFreeString - Free string
- ✅ LimaFreeInfo - Free info struct
- ✅ LimaFreeList - Free list

## Future Enhancements

Potential additions:

- Async/await support
- Builder pattern for instance creation
- Stream-based log access
- Callback support for events
- More comprehensive examples
- Integration tests

## Contributing

See `CONTRIBUTING.md` for development guidelines.

## License

Apache-2.0 (same as Lima)
