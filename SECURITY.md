# Security Policy

## Supported Versions

| Version | Supported          |
| ------- | ------------------ |
| 0.1.x   | :white_check_mark: |

## Reporting a Vulnerability

We take security seriously. If you discover a security vulnerability, please report it responsibly.

### How to Report

1. **DO NOT** open a public issue
2. Email security concerns to: security@rustjs.dev (placeholder)
3. Include:
   - Description of the vulnerability
   - Steps to reproduce
   - Potential impact
   - Suggested fix (if any)

### Response Timeline

- **Acknowledgment**: Within 48 hours
- **Initial assessment**: Within 1 week
- **Fix released**: As soon as possible, depending on severity

## Security Best Practices

When using RustJS:

1. Keep your RustJS version updated
2. Validate all inputs from untrusted sources
3. Use the principle of least privilege
4. Review code before executing untrusted JavaScript
5. Be cautious with file system operations

## Security Features

RustJS includes several security features:

- Sandboxed JavaScript execution via QuickJS
- Memory-safe Rust implementation
- No unsafe code in the runtime
- Controlled access to system resources

## Acknowledgments

We thank security researchers who responsibly disclose vulnerabilities.
