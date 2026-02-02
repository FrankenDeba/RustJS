.PHONY: all build test clean install release fmt clippy doc example help

# Default target
all: build

# Build debug version
build:
	cargo build

# Build release version
release:
	cargo build --release

# Run all tests
test:
	cargo test

# Run tests with output
test-verbose:
	cargo test -- --nocapture

# Run only unit tests
test-unit:
	cargo test -p rustjs_quickjs

# Run only integration tests
test-integration:
	cargo test -p rustjs_cli --test integration_tests

# Format code
fmt:
	cargo fmt

# Check formatting
fmt-check:
	cargo fmt -- --check

# Run clippy lints
clippy:
	cargo clippy -- -D warnings

# Generate documentation
doc:
	cargo doc --no-deps --open

# Clean build artifacts
clean:
	cargo clean
	rm -rf target/

# Install locally (requires cargo install)
install: release
	cp target/release/rustjs ~/.cargo/bin/ 2>/dev/null || \
	cp target/release/rustjs /usr/local/bin/

# Run example
example:
	./target/release/rustjs examples/simple.js

# Run all examples
examples:
	@echo "Running all examples..."
	@for f in examples/*.js; do \
		echo "Running $$f..."; \
		./target/release/rustjs "$$f"; \
	done

# Build for multiple targets
dist:
	@echo "Building for multiple targets..."
	cargo build --release --target x86_64-unknown-linux-gnu 2>/dev/null || echo "Linux build skipped"
	cargo build --release --target x86_64-apple-darwin 2>/dev/null || echo "macOS build skipped"
	cargo build --release --target x86_64-pc-windows-gnu 2>/dev/null || echo "Windows build skipped"

# Run benchmarks
bench:
	cargo run --example benchmark --release

# Check for security vulnerabilities
audit:
	cargo audit

# Update dependencies
update:
	cargo update

# Show help
help:
	@echo "Available targets:"
	@echo "  make build          - Build debug version"
	@echo "  make release        - Build optimized release version"
	@echo "  make test           - Run all tests"
	@echo "  make test-unit      - Run unit tests only"
	@echo "  make test-integration - Run integration tests only"
	@echo "  make fmt            - Format code"
	@echo "  make clippy         - Run clippy lints"
	@echo "  make doc            - Generate documentation"
	@echo "  make clean          - Clean build artifacts"
	@echo "  make install        - Install binary locally"
	@echo "  make example        - Run example script"
	@echo "  make examples       - Run all examples"
	@echo "  make bench          - Run benchmarks"
	@echo "  make help           - Show this help"
