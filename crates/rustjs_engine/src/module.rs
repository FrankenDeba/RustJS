//! Module loading abstraction

use async_trait::async_trait;
use std::collections::HashMap;

use crate::error::JsResult;
use crate::value::JsValue;

/// Module type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModuleType {
    /// ES Module
    ESM,
    /// CommonJS Module
    CJS,
    /// JSON Module
    JSON,
    /// WebAssembly Module
    WASM,
    /// Built-in Module
    Builtin,
}

/// Module metadata
#[derive(Debug, Clone)]
pub struct ModuleInfo {
    /// Module specifier (URL or path)
    pub specifier: String,
    /// Module type
    pub module_type: ModuleType,
    /// Module source code
    pub source: Option<String>,
    /// Module exports
    pub exports: HashMap<String, JsValue>,
    /// Whether the module is evaluated
    pub evaluated: bool,
    /// Module dependencies
    pub dependencies: Vec<String>,
}

impl ModuleInfo {
    /// Create a new module info
    pub fn new(specifier: impl Into<String>, module_type: ModuleType) -> Self {
        Self {
            specifier: specifier.into(),
            module_type,
            source: None,
            exports: HashMap::new(),
            evaluated: false,
            dependencies: Vec::new(),
        }
    }
    
    /// Create a module with source
    pub fn with_source(specifier: impl Into<String>, module_type: ModuleType, source: impl Into<String>) -> Self {
        Self {
            specifier: specifier.into(),
            module_type,
            source: Some(source.into()),
            exports: HashMap::new(),
            evaluated: false,
            dependencies: Vec::new(),
        }
    }
}

/// Represents a loaded JavaScript module
#[derive(Debug, Clone)]
pub struct JsModule {
    /// Module specifier
    pub specifier: String,
    /// Module type
    pub module_type: ModuleType,
    /// Module source code
    pub source: String,
    /// Module exports
    pub exports: HashMap<String, JsValue>,
    /// Default export
    pub default_export: Option<JsValue>,
    /// Module namespace object
    pub namespace: Option<JsValue>,
}

impl JsModule {
    /// Create a new module
    pub fn new(specifier: impl Into<String>, source: impl Into<String>) -> Self {
        Self {
            specifier: specifier.into(),
            module_type: ModuleType::ESM,
            source: source.into(),
            exports: HashMap::new(),
            default_export: None,
            namespace: None,
        }
    }
    
    /// Set the module type
    pub fn with_type(mut self, module_type: ModuleType) -> Self {
        self.module_type = module_type;
        self
    }
    
    /// Add an export
    pub fn add_export(mut self, name: impl Into<String>, value: JsValue) -> Self {
        self.exports.insert(name.into(), value);
        self
    }
    
    /// Set the default export
    pub fn with_default_export(mut self, value: JsValue) -> Self {
        self.default_export = Some(value);
        self
    }
    
    /// Get an export by name
    pub fn get_export(&self, name: &str) -> Option<&JsValue> {
        self.exports.get(name)
    }
    
    /// Get the default export
    pub fn get_default(&self) -> Option<&JsValue> {
        self.default_export.as_ref()
    }
}

/// Module loader trait for loading modules from various sources
#[async_trait]
pub trait ModuleLoader: Send + Sync {
    /// Resolve a module specifier to an absolute URL/path
    async fn resolve(&self, specifier: &str, referrer: Option<&str>) -> JsResult<String>;
    
    /// Load a module from a specifier
    async fn load(&self, specifier: &str) -> JsResult<JsModule>;
    
    /// Check if a module is cached
    fn is_cached(&self, specifier: &str) -> bool;
    
    /// Get a cached module
    fn get_cached(&self, specifier: &str) -> Option<JsModule>;
    
    /// Cache a module
    fn cache(&self, module: JsModule) -> JsResult<()>;
    
    /// Invalidate the cache for a specifier
    fn invalidate(&self, specifier: &str) -> JsResult<()>;
    
    /// Clear all cached modules
    fn clear_cache(&self) -> JsResult<()>;
    
    /// Get all cached module specifiers
    fn cached_modules(&self) -> Vec<String>;
}

/// Synchronous module loader (for contexts that don't need async)
pub trait SyncModuleLoader: Send + Sync {
    /// Resolve a module specifier
    fn resolve(&self, specifier: &str, referrer: Option<&str>) -> JsResult<String>;
    
    /// Load a module
    fn load(&self, specifier: &str) -> JsResult<JsModule>;
    
    /// Check if a module is cached
    fn is_cached(&self, specifier: &str) -> bool;
    
    /// Get a cached module
    fn get_cached(&self, specifier: &str) -> Option<JsModule>;
}

/// Module loading options
#[derive(Debug, Clone)]
pub struct ModuleOptions {
    /// Enable ES modules
    pub esm: bool,
    /// Enable CommonJS modules
    pub cjs: bool,
    /// Enable JSON modules
    pub json: bool,
    /// Enable WASM modules
    pub wasm: bool,
    /// Import map (for remapping imports)
    pub import_map: HashMap<String, String>,
    /// Base URL for relative imports
    pub base_url: Option<String>,
}

impl Default for ModuleOptions {
    fn default() -> Self {
        Self {
            esm: true,
            cjs: true,
            json: true,
            wasm: false,
            import_map: HashMap::new(),
            base_url: None,
        }
    }
}
