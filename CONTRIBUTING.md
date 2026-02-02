# Contributing to RustJS

Thank you for your interest in contributing to RustJS! We welcome contributions from everyone.

## Getting Started

1. Fork the repository
2. Clone your fork: `git clone https://github.com/YOUR_USERNAME/rustjs.git`
3. Create a branch: `git checkout -b my-feature-branch`
4. Make your changes
5. Run tests: `cargo test`
6. Commit: `git commit -m "Add feature"`
7. Push: `git push origin my-feature-branch`
8. Open a Pull Request

## Development Setup

### Prerequisites

- Rust 1.75 or higher
- Cargo (comes with Rust)

### Building

```bash
# Debug build
cargo build

# Release build
cargo build --release

# Run tests
cargo test

# Run a specific test
cargo test test_name
```

## Code Style

- Follow the Rust style guidelines (enforced by `cargo fmt`)
- Run `cargo clippy` and address warnings before submitting
- Add documentation comments for public APIs
- Keep functions focused and modular

## Testing

- Add tests for new features
- Ensure all tests pass before submitting PR
- Include both unit tests and integration tests where appropriate

## Documentation

- Update README.md if adding new features
- Add examples for significant features
- Update CHANGELOG.md with your changes

## Pull Request Process

1. Update the CHANGELOG.md with details of your changes
2. Ensure all tests pass
3. Update documentation as needed
4. Request review from maintainers
5. Address feedback promptly

## Code of Conduct

This project adheres to a code of conduct. By participating, you are expected to uphold this code:

- Be respectful and inclusive
- Welcome newcomers
- Accept constructive criticism gracefully
- Focus on what's best for the community

## Questions?

- Open an issue for bugs or feature requests
- Join discussions in existing issues
- Read the documentation in the `docs/` folder

Thank you for contributing! 🎉
