# Contributing to Lima Rust Bindings

Thank you for your interest in contributing! This document provides guidelines for contributing to the Lima Rust bindings.

## Development Setup

### Prerequisites

1. Rust toolchain (stable channel recommended)
2. Lima C library built with `make c-archive` from the parent directory
3. Basic familiarity with FFI and unsafe Rust

### Building

```bash
cd lima-rs
cargo build
```

### Running Tests

```bash
cargo test
```

### Running Examples

```bash
cargo run --example basic
cargo run --example manage_multiple
```

## Code Style

We follow the standard Rust style guidelines:

### Formatting

All code must be formatted with `rustfmt`:

```bash
cargo fmt
```

Check formatting without modifying files:

```bash
cargo fmt -- --check
```

### Linting

Code must pass `clippy` without warnings:

```bash
cargo clippy -- -D warnings
```

## Documentation

All public APIs must be documented:

- Module-level documentation explaining the module's purpose
- Type documentation explaining what the type represents
- Function documentation with:
  - Summary of what the function does
  - `# Arguments` section for parameters
  - `# Returns` section explaining the return value
  - `# Errors` section for fallible functions
  - `# Safety` section for unsafe functions
  - `# Examples` section with working examples
  - `# Panics` section if applicable

### Example Documentation

```rust
/// Creates a new Lima instance with the given configuration.
///
/// This function allocates resources and creates a new Lima VM instance.
/// The instance must be explicitly started with [`Instance::start`].
///
/// # Arguments
///
/// * `name` - The name for the new instance
/// * `config` - Configuration data as bytes
///
/// # Returns
///
/// A new `Instance` handle on success.
///
/// # Errors
///
/// Returns [`Error::FailedToCreate`] if instance creation fails.
///
/// # Examples
///
/// ```no_run
/// use lima::Instance;
///
/// let config = br#"{"cpus": 2}"#;
/// let instance = Instance::new("my-vm", config)?;
/// # Ok::<(), lima::Error>(())
/// ```
pub fn new(name: &str, config: &[u8]) -> Result<Self> {
    // implementation
}
```

### Generating Documentation

```bash
cargo doc --open --no-deps
```

## Safety Guidelines

When working with unsafe code:

1. **Minimize unsafe blocks**: Keep unsafe code as small as possible
2. **Document safety invariants**: Explain why the unsafe code is safe
3. **Null pointer checks**: Always check C pointers before dereferencing
4. **Memory management**: Ensure all allocated memory is freed
5. **String handling**: Validate UTF-8 when converting C strings
6. **Error handling**: Check all C error codes

### Example Unsafe Code

```rust
/// Gets the instance name.
///
/// # Safety
///
/// This function is safe because:
/// - We verify handle is valid before calling
/// - We check for null pointer before dereferencing
/// - We free the C string after conversion
/// - We validate UTF-8 during conversion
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
```

## Testing

### Unit Tests

Add unit tests in the same file as the code:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_status_predicates() {
        assert!(Status::Running.is_running());
        assert!(!Status::Stopped.is_running());
    }
}
```

### Integration Tests

Integration tests should go in the `tests/` directory.

### Doc Tests

Examples in documentation are automatically tested:

```rust
/// # Examples
///
/// ```
/// use lima::Status;
/// assert!(Status::Running.is_running());
/// ```
```

## Pull Request Process

1. **Fork and branch**: Create a feature branch from `main`
2. **Make changes**: Implement your feature or fix
3. **Format**: Run `cargo fmt`
4. **Lint**: Run `cargo clippy` and fix all warnings
5. **Test**: Run `cargo test` and ensure all tests pass
6. **Document**: Add/update documentation
7. **Examples**: Add examples if introducing new features
8. **Commit**: Write clear, descriptive commit messages
9. **Push**: Push to your fork
10. **PR**: Open a pull request with description

### Commit Messages

Use clear, descriptive commit messages:

```
Add support for instance snapshots

- Add Snapshot struct and methods
- Implement create_snapshot() and restore_snapshot()
- Add snapshot-related error types
- Update documentation with snapshot examples
```

## API Design Principles

### Rust Idioms

- Use `Result<T, Error>` for fallible operations
- Implement `Drop` for resource cleanup
- Use builder pattern for complex construction
- Provide iterator-based APIs where appropriate

### Error Handling

- Create specific error variants for different failure modes
- Include context in error messages
- Preserve error chains where possible

### Performance

- Minimize allocations
- Use zero-cost abstractions
- Avoid unnecessary copying
- Profile before optimizing

### Safety

- Prefer safe APIs over unsafe
- Encapsulate all unsafe code in safe wrappers
- Document all safety invariants

## Module Organization

- `sys.rs` - Raw FFI bindings (unsafe)
- `error.rs` - Error types and conversions
- `status.rs` - Status enums and helpers
- `instance.rs` - Safe instance wrapper
- `lib.rs` - Public API and documentation

## Adding New Functionality

When adding new Lima C API functions:

1. Add the unsafe binding to `sys.rs`
2. Add any new error codes to `error.rs`
3. Add the safe wrapper to `instance.rs` or a new module
4. Document thoroughly with examples
5. Add tests
6. Update examples if applicable

## Questions?

If you have questions about contributing, please:

1. Check existing documentation
2. Look at similar code in the codebase
3. Open a GitHub issue for discussion

## License

By contributing, you agree that your contributions will be licensed under the Apache-2.0 license.
