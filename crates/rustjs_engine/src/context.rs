//! JavaScript context abstraction

use crate::error::JsResult;
use crate::value::JsValue;

/// Options for creating a new context
#[derive(Debug, Clone)]
pub struct ContextOptions {
    /// Enable strict mode by default
    pub strict_mode: bool,
    /// Enable ES6 module support
    pub esm_support: bool,
    /// Maximum stack size in bytes
    pub max_stack_size: Option<usize>,
    /// Custom global object properties
    pub global_properties: Vec<(String, JsValue)>,
}

impl Default for ContextOptions {
    fn default() -> Self {
        Self {
            strict_mode: true,
            esm_support: true,
            max_stack_size: None,
            global_properties: Vec::new(),
        }
    }
}

/// Trait for JavaScript execution contexts
pub trait JsContext: Send + Sync {
    /// Get a context identifier
    fn id(&self) -> u64;

    /// Execute JavaScript code in this context
    fn eval(&self, code: &str, filename: Option<&str>) -> JsResult<JsValue>;

    /// Get a global variable
    fn get_global(&self, name: &str) -> JsResult<JsValue>;

    /// Set a global variable
    fn set_global(&self, name: &str, value: JsValue) -> JsResult<()>;

    /// Delete a global variable
    fn delete_global(&self, name: &str) -> JsResult<bool>;

    /// Check if a global variable exists
    fn has_global(&self, name: &str) -> bool;

    /// Call a function
    fn call(&self, func: &JsValue, this: Option<&JsValue>, args: &[JsValue]) -> JsResult<JsValue>;

    /// Get the context's global object as a value
    fn global_object(&self) -> JsResult<JsValue>;

    /// Check if the context has an exception pending
    fn has_exception(&self) -> bool;

    /// Get and clear the pending exception
    fn get_exception(&self) -> JsResult<Option<JsValue>>;

    /// Run garbage collection in this context
    fn gc(&self);

    /// Get memory usage for this context
    fn memory_usage(&self) -> crate::traits::MemoryUsage;
}
