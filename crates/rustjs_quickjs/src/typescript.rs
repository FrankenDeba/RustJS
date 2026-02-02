//! TypeScript transpilation support for RustJS
//!
//! Simple TypeScript to JavaScript transpilation

/// Strip TypeScript types and convert to JavaScript
/// This is a basic implementation - full support requires a proper parser
pub fn transpile(source: &str) -> String {
    let mut result = source.to_string();

    // Remove type annotations (very basic approach)
    // This is a placeholder - proper implementation would use a parser

    // Remove : type annotations from variable declarations
    // e.g., let x: number = 5 -> let x = 5
    result = result.replace(": number", "");
    result = result.replace(": string", "");
    result = result.replace(": boolean", "");
    result = result.replace(": any", "");

    // Remove interface declarations (basic)
    // This is a very naive approach

    // Remove type assertions
    // e.g., x as number -> x
    result = result.replace(" as number", "");
    result = result.replace(" as string", "");
    result = result.replace(" as boolean", "");
    result = result.replace(" as any", "");

    result
}

/// Check if a file is TypeScript
pub fn is_typescript(path: &str) -> bool {
    path.ends_with(".ts") || path.ends_with(".tsx")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transpile_basic_types() {
        let ts = "let x: number = 5;";
        let js = transpile(ts);
        assert!(!js.contains(": number"));
        assert!(js.contains("let x = 5;"));
    }

    #[test]
    fn test_transpile_string_type() {
        let ts = "let name: string = 'test';";
        let js = transpile(ts);
        assert!(!js.contains(": string"));
        assert!(js.contains("let name = 'test';"));
    }

    #[test]
    fn test_is_typescript() {
        assert!(is_typescript("file.ts"));
        assert!(is_typescript("file.tsx"));
        assert!(!is_typescript("file.js"));
        assert!(!is_typescript("file.jsx"));
    }
}
