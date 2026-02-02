//! Module system for loading and executing ES modules

use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Module loader for ES modules
pub struct ModuleLoader {
    modules: HashMap<String, String>,
    base_path: PathBuf,
}

impl ModuleLoader {
    pub fn new(base_path: impl AsRef<Path>) -> Self {
        Self {
            modules: HashMap::new(),
            base_path: base_path.as_ref().to_path_buf(),
        }
    }

    /// Load a module from a specifier
    pub fn load(&self, specifier: &str) -> anyhow::Result<String> {
        // Check if already loaded
        if let Some(source) = self.modules.get(specifier) {
            return Ok(source.clone());
        }

        // Resolve the path
        let path = self.resolve(specifier)?;

        // Read the file
        let source = std::fs::read_to_string(&path)
            .map_err(|e| anyhow::anyhow!("Failed to load module '{}': {}", specifier, e))?;

        Ok(source)
    }

    /// Resolve a module specifier to a path
    fn resolve(&self, specifier: &str) -> anyhow::Result<PathBuf> {
        // Handle relative imports
        if specifier.starts_with("./") || specifier.starts_with("../") {
            let path = self.base_path.join(specifier);
            if path.exists() {
                return Ok(path);
            }
            // Try with .js extension
            let path_with_ext = path.with_extension("js");
            if path_with_ext.exists() {
                return Ok(path_with_ext);
            }
        }

        Err(anyhow::anyhow!("Cannot resolve module: {}", specifier))
    }

    /// Register a built-in module
    pub fn register_builtin(&mut self, name: &str, source: &str) {
        self.modules.insert(name.to_string(), source.to_string());
    }
}

/// Module resolver that handles import/export transformations
pub struct ModuleResolver;

impl ModuleResolver {
    /// Transform ES module code to work with our runtime
    /// This is a simple transformation that replaces imports with object lookups
    pub fn transform(source: &str, _specifier: &str) -> String {
        // For now, just return the source as-is
        // A full implementation would parse and transform imports/exports
        // This is a placeholder for proper module support
        source.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::TempDir;

    #[test]
    fn test_load_relative_module() {
        let dir = TempDir::new().unwrap();
        let module_path = dir.path().join("math.js");
        let mut file = std::fs::File::create(&module_path).unwrap();
        writeln!(file, "export function add(a, b) {{ return a + b; }}").unwrap();

        let loader = ModuleLoader::new(dir.path());
        let source = loader.load("./math.js").unwrap();

        assert!(source.contains("export function add"));
    }

    #[test]
    fn test_resolve_with_extension() {
        let dir = TempDir::new().unwrap();
        let module_path = dir.path().join("utils.js");
        let mut file = std::fs::File::create(&module_path).unwrap();
        writeln!(file, "// utils").unwrap();

        let loader = ModuleLoader::new(dir.path());
        let path = loader.resolve("./utils").unwrap();

        assert_eq!(path, module_path);
    }

    #[test]
    fn test_register_builtin() {
        let dir = TempDir::new().unwrap();
        let mut loader = ModuleLoader::new(dir.path());
        loader.register_builtin("std:math", "export const PI = 3.14159;");

        let source = loader.load("std:math").unwrap();
        assert_eq!(source, "export const PI = 3.14159;");
    }
}
