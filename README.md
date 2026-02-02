# RustJS

[![CI](https://github.com/rustjs/rustjs/actions/workflows/ci.yml/badge.svg)](https://github.com/rustjs/rustjs/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust Version](https://img.shields.io/badge/rust-1.75%2B-blue.svg)](https://www.rust-lang.org)
[![Version](https://img.shields.io/badge/version-0.1.0-green.svg)](https://github.com/rustjs/rustjs/releases)

> ⚡ A simple, fast JavaScript runtime built in Rust using QuickJS.

[Installation](#installation) • [Usage](#usage) • [Documentation](#documentation) • [Contributing](#contributing) • [License](#license)

---

## Overview

RustJS is a minimal JavaScript runtime focused on **simplicity** and **speed**. Built on QuickJS, it provides sub-millisecond startup times and a compact binary (~1.7MB), making it perfect for CLI tools, scripting, and embedded JavaScript execution.

### Why RustJS?

- 🚀 **Lightning Fast**: ~1ms cold start time
- 📦 **Tiny Binary**: Only 1.7MB (release build)
- 🛡️ **Safe**: Memory-safe Rust implementation
- 📚 **Familiar**: Standard JavaScript with Node.js-like APIs
- 🔧 **Hackable**: Easy to extend and customize

## Features

### ✅ Core JavaScript
- ES2020 support via QuickJS 0.11
- Standard JavaScript features (functions, classes, async/await)
- Template literals and arrow functions
- Array and object methods

### ✅ Console API
Full console support for debugging:
```javascript
console.log("Hello", "World", 123);
console.error("Error message");
console.warn("Warning");
console.info("Info message");
```

### ✅ File System APIs
Node.js-compatible fs module:
```javascript
// Read file
const content = fs.readFileSync("./file.txt");

// Write file
fs.writeFileSync("./file.txt", "Hello!");

// Check existence
if (fs.existsSync("./file.txt")) {
    console.log("File exists!");
}

// Create directory
fs.mkdirSync("./new-folder");
```

### ✅ ES Modules
Basic module system support:
```javascript
// Import from relative paths
import { add } from "./math.js";

// Export functions
export function multiply(a, b) {
    return a * b;
}
```

### ✅ TypeScript Support
Basic TypeScript transpilation:
```typescript
let count: number = 0;
function greet(name: string): string {
    return `Hello, ${name}!`;
}
```

### ✅ HTTP Server
Foundation for HTTP server functionality:
```javascript
// Server creation (requires async runtime for full implementation)
const server = new HttpServer(3000);
```

## Installation

### From Source

```bash
# Clone the repository
git clone https://github.com/rustjs/rustjs.git
cd rustjs

# Build release version
cargo build --release

# The binary will be at ./target/release/rustjs
```

### Prerequisites

- Rust 1.75 or higher
- Cargo (comes with Rust)

### Pre-built Binaries

Download pre-built binaries from the [releases page](https://github.com/rustjs/rustjs/releases).

## Usage

### Command Line

```bash
# Evaluate an expression
rustjs -e "2 + 2"
# Output: 4

# Run a JavaScript file
rustjs script.js

# Start interactive REPL
rustjs
```

### JavaScript File Example

```javascript
// script.js
console.log("Hello from RustJS!");

// File operations
const data = fs.readFileSync("./data.json");
const obj = JSON.parse(data);
console.log("Loaded:", obj.name);

// Array operations
const numbers = [1, 2, 3, 4, 5];
const sum = numbers.reduce((a, b) => a + b, 0);
console.log("Sum:", sum);

// Template literals
const message = `Sum of ${numbers.length} numbers is ${sum}`;
console.log(message);
```

### REPL Mode

```bash
$ rustjs
> 2 + 2
4
> const arr = [1, 2, 3];
undefined
> arr.map(x => x * 2)
[2, 4, 6]
> .exit
```

## Documentation

- [API Documentation](docs/API.md) - Complete API reference
- [Contributing Guide](CONTRIBUTING.md) - How to contribute
- [Changelog](CHANGELOG.md) - Version history
- [Examples](examples/) - Example scripts

## Performance

| Metric | RustJS | Node.js | Deno | Bun |
|--------|--------|---------|------|-----|
| **Startup** | ~1ms | ~40ms | ~20ms | ~5ms |
| **Binary** | 1.7MB | ~80MB | ~50MB | ~90MB |
| **Memory** | ~2MB | ~30MB | ~25MB | ~20MB |

*Benchmarks run on Linux x86_64*

## Project Structure

```
rustjs/
├── crates/
│   ├── rustjs_quickjs/    # Core JavaScript engine
│   ├── rustjs_core/       # Runtime foundation
│   └── rustjs_cli/        # Command-line interface
├── examples/              # Example scripts
├── tests/                 # Test suites
├── docs/                  # Documentation
├── .github/               # GitHub workflows
├── Cargo.toml            # Workspace configuration
├── LICENSE               # MIT License
└── README.md             # This file
```

## Testing

```bash
# Run all tests
cargo test

# Run specific package tests
cargo test -p rustjs_quickjs
cargo test -p rustjs_cli

# Run integration tests
cargo test -p rustjs_cli --test integration_tests
```

## Contributing

We welcome contributions! Please see our [Contributing Guide](CONTRIBUTING.md) for details.

### Quick Start

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Make your changes
4. Run tests (`cargo test`)
5. Commit your changes (`git commit -m 'Add amazing feature'`)
6. Push to the branch (`git push origin feature/amazing-feature`)
7. Open a Pull Request

## Roadmap

- [x] Console API
- [x] File System APIs
- [x] Module System
- [x] TypeScript Support
- [x] HTTP Server foundation
- [ ] Async/await support
- [ ] npm compatibility
- [ ] WebSocket support
- [ ] Crypto APIs
- [ ] Stream APIs
- [ ] Workers/Threads

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Acknowledgments

- Built on [QuickJS](https://bellard.org/quickjs/) by Fabrice Bellard
- Inspired by Node.js, Deno, and Bun
- Thanks to all contributors!

## Support

- 🐛 [Report bugs](https://github.com/rustjs/rustjs/issues)
- 💡 [Request features](https://github.com/rustjs/rustjs/issues)
- 💬 [Discussions](https://github.com/rustjs/rustjs/discussions)

---

**Made with ❤️ by the RustJS team**
