.PHONY: all build test doc clean examples help

# Default target
all: build

# Build the library
build:
	cargo build

# Build in release mode
release:
	cargo build --release

# Run tests
test:
	cargo test

# Generate and open documentation
doc:
	cargo doc --open --no-deps

# Run clippy linter
lint:
	cargo clippy -- -D warnings

# Format code
fmt:
	cargo fmt

# Check formatting
fmt-check:
	cargo fmt -- --check

# Run all examples
examples:
	@echo "Running basic example..."
	cargo run --example basic

# Clean build artifacts
clean:
	cargo clean

# Check that everything compiles
check:
	cargo check

# Help message
help:
	@echo "Available targets:"
	@echo "  build       - Build the library (debug)"
	@echo "  release     - Build the library (release)"
	@echo "  test        - Run tests"
	@echo "  doc         - Generate and open documentation"
	@echo "  lint        - Run clippy linter"
	@echo "  fmt         - Format code"
	@echo "  fmt-check   - Check code formatting"
	@echo "  examples    - Run examples"
	@echo "  check       - Check that code compiles"
	@echo "  clean       - Remove build artifacts"
	@echo "  help        - Show this help message"
