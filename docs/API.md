# RustJS API Documentation

## Console API

The console module provides standard output methods for debugging.

### console.log(...args)

Prints arguments to stdout.

**Parameters:**
- `...args` - Any number of arguments of any type

**Example:**
```javascript
console.log("Hello");
console.log("Value:", 42, true);
```

### console.error(...args)

Prints arguments to stderr.

**Parameters:**
- `...args` - Any number of arguments of any type

**Example:**
```javascript
console.error("Error occurred!");
console.error("Details:", { code: 500 });
```

### console.warn(...args)

Prints warning messages to stderr with "Warning:" prefix.

**Parameters:**
- `...args` - Any number of arguments of any type

**Example:**
```javascript
console.warn("Deprecated function used");
```

### console.info(...args)

Prints informational messages to stdout.

**Parameters:**
- `...args` - Any number of arguments of any type

**Example:**
```javascript
console.info("Application started");
```

## File System API

The `fs` module provides file system operations.

### fs.readFileSync(path)

Reads the entire contents of a file synchronously.

**Parameters:**
- `path` (string) - Path to the file

**Returns:**
- `string` - File contents

**Throws:**
- Error if file doesn't exist or can't be read

**Example:**
```javascript
const content = fs.readFileSync("./file.txt");
console.log(content);
```

### fs.writeFileSync(path, content)

Writes data to a file synchronously, replacing the file if it exists.

**Parameters:**
- `path` (string) - Path to the file
- `content` (string) - Data to write

**Returns:**
- `boolean` - `true` on success, `false` on failure

**Example:**
```javascript
fs.writeFileSync("./file.txt", "Hello, World!");
```

### fs.existsSync(path)

Checks if a file or directory exists.

**Parameters:**
- `path` (string) - Path to check

**Returns:**
- `boolean` - `true` if exists, `false` otherwise

**Example:**
```javascript
if (fs.existsSync("./file.txt")) {
    console.log("File exists!");
}
```

### fs.mkdirSync(path)

Creates a directory synchronously.

**Parameters:**
- `path` (string) - Path to create

**Returns:**
- `boolean` - `true` on success, `false` on failure

**Example:**
```javascript
fs.mkdirSync("./new-directory");
```

## Module System

RustJS supports ES modules with `import` and `export` statements.

### Import

```javascript
// Import default export
import myModule from "./module.js";

// Import named exports
import { add, subtract } from "./math.js";

// Import all exports
import * as math from "./math.js";
```

### Export

```javascript
// Named exports
export function add(a, b) {
    return a + b;
}

export const PI = 3.14159;

// Default export
export default function() {
    return "Hello!";
}

// Export from another module
export { add, subtract } from "./math.js";
```

## HTTP Server API

Basic HTTP server support (requires async runtime for full implementation).

### HttpServer

```javascript
// Create server
const server = new HttpServer(3000);

// Start server
server.start((request) => {
    return Response.ok("Hello, World!");
});
```

### Response

Helper methods for creating HTTP responses:

- `Response.ok(body)` - 200 OK response
- `Response.notFound()` - 404 Not Found response
- `Response.json(data)` - JSON response with 200 status

## TypeScript Support

RustJS includes basic TypeScript transpilation.

### Supported Features

- Type annotations stripping
- Type assertions removal
- Interface declarations
- Type aliases

### Example

```typescript
// TypeScript
function greet(name: string): string {
    return `Hello, ${name}!`;
}

let count: number = 0;
const items: string[] = ["a", "b", "c"];

// Compiles to JavaScript
function greet(name) {
    return `Hello, ${name}!`;
}

let count = 0;
const items = ["a", "b", "c"];
```

## CLI Commands

### Evaluate Expression

```bash
rustjs -e "2 + 2"
```

### Run File

```bash
rustjs script.js
```

### Start REPL

```bash
rustjs
```

### Show Version

```bash
rustjs --version
```

### Show Help

```bash
rustjs --help
```
