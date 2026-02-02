# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2025-02-02

### Added
- Initial release of RustJS
- QuickJS-based JavaScript execution engine
- Command-line interface with `run`, `eval`, and REPL modes
- Console API: `console.log`, `console.error`, `console.warn`, `console.info`
- File System APIs:
  - `fs.readFileSync(path)` - Read file contents
  - `fs.writeFileSync(path, content)` - Write file contents
  - `fs.existsSync(path)` - Check if file exists
  - `fs.mkdirSync(path)` - Create directories
- ES Module system support (basic import/export resolution)
- TypeScript transpilation (basic type stripping)
- HTTP server foundation with response builders
- Comprehensive test suite (57 tests)
- Examples and documentation

### Features
- **Fast startup**: ~1ms cold start time
- **Small binary**: 1.7MB release build
- **ES2020 support**: Via QuickJS 0.11
- **Cross-platform**: Linux, macOS, Windows support

### Security
- Sandboxed JavaScript execution
- Safe FFI bindings via rquickjs

[0.1.0]: https://github.com/rustjs/rustjs/releases/tag/v0.1.0
