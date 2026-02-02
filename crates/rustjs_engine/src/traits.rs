//! Core traits for JavaScript engine abstraction

use async_trait::async_trait;
use std::fmt;
use std::sync::Arc;

use crate::context::JsContext;
use crate::error::JsResult;
use crate::module::ModuleLoader;
use crate::runtime::{JsRuntime, RuntimeOptions, RuntimeStats};
use crate::script::JsScript;
use crate::value::JsValue;

/// Supported JavaScript engine types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EngineType {
    /// QuickJS engine - fast startup, small binary
    QuickJS,
    /// V8 engine - JIT compilation, maximum performance
    V8,
}

impl fmt::Display for EngineType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EngineType::QuickJS => write!(f, "QuickJS"),
            EngineType::V8 => write!(f, "V8"),
        }
    }
}

impl EngineType {
    /// Check if this engine supports JIT compilation
    pub fn supports_jit(&self) -> bool {
        match self {
            EngineType::QuickJS => false,
            EngineType::V8 => true,
        }
    }
    
    /// Get the typical binary size overhead for this engine
    pub fn binary_size_overhead(&self) -> &'static str {
        match self {
            EngineType::QuickJS => "~1MB",
            EngineType::V8 => "~15-20MB",
        }
    }
    
    /// Get the typical startup time for this engine
    pub fn typical_startup_time(&self) -> &'static str {
        match self {
            EngineType::QuickJS => "<1ms",
            EngineType::V8 => "5-20ms",
        }
    }
}

/// Factory for creating JavaScript engines
pub trait EngineFactory: Send + Sync {
    /// Create a new engine instance
    fn create(&self, options: RuntimeOptions) -> JsResult<Arc<dyn Engine>>;
    
    /// Get the engine type this factory creates
    fn engine_type(&self) -> EngineType;
    
    /// Check if the engine is available (compiled in)
    fn is_available(&self) -> bool;
}

/// Core trait for JavaScript engines
#[async_trait]
pub trait Engine: Send + Sync {
    /// Get the engine type
    fn engine_type(&self) -> EngineType;
    
    /// Get the engine version
    fn version(&self) -> &str;
    
    /// Get runtime statistics
    fn stats(&self) -> RuntimeStats;
    
    /// Reset runtime statistics
    fn reset_stats(&self);
    
    /// Execute a JavaScript script
    async fn execute_script(&self, script: &JsScript) -> JsResult<JsValue>;
    
    /// Execute a JavaScript script synchronously
    fn execute_script_sync(&self, script: &JsScript) -> JsResult<JsValue>;
    
    /// Create a new execution context
    fn create_context(&self) -> JsResult<Box<dyn JsContext>>;
    
    /// Evaluate a module
    async fn eval_module(&self, specifier: &str, source: &str, loader: Arc<dyn ModuleLoader>) -> JsResult<JsValue>;
    
    /// Call a JavaScript function by name
    async fn call_function(&self, name: &str, args: Vec<JsValue>) -> JsResult<JsValue>;
    
    /// Get a global variable
    fn get_global(&self, name: &str) -> JsResult<JsValue>;
    
    /// Set a global variable
    fn set_global(&self, name: &str, value: JsValue) -> JsResult<()>;
    
    /// Register a native function
    fn register_function(&self, name: &str, func: NativeFunction) -> JsResult<()>;
    
    /// Check if the engine supports JIT compilation
    fn supports_jit(&self) -> bool {
        self.engine_type().supports_jit()
    }
    
    /// Enable or disable JIT compilation
    fn set_jit_enabled(&self, enabled: bool) -> JsResult<()>;
    
    /// Check if JIT is currently enabled
    fn is_jit_enabled(&self) -> bool;
    
    /// Compile script to bytecode for caching
    fn compile_to_bytecode(&self, script: &JsScript) -> JsResult<Vec<u8>>;
    
    /// Execute bytecode
    fn execute_bytecode(&self, bytecode: &[u8]) -> JsResult<JsValue>;
    
    /// Perform garbage collection
    fn gc(&self) -> JsResult<()>;
    
    /// Get memory usage statistics
    fn memory_usage(&self) -> MemoryUsage;
    
    /// Set memory limit
    fn set_memory_limit(&self, limit: usize) -> JsResult<()>;
    
    /// Set execution time limit (in milliseconds)
    fn set_time_limit(&self, limit: u64) -> JsResult<()>;
    
    /// Check if the engine is in an exception state
    fn has_exception(&self) -> bool;
    
    /// Get and clear the current exception
    fn get_exception(&self) -> JsResult<Option<JsValue>>;
    
    /// Dispose of the engine and free resources
    fn dispose(&self) -> JsResult<()>;
}

/// Native function type that can be registered with the engine
pub type NativeFunction = Box<dyn Fn(Vec<JsValue>) -> JsResult<JsValue> + Send + Sync>;

/// Memory usage statistics
#[derive(Debug, Clone, Default)]
pub struct MemoryUsage {
    /// Memory used by the JS heap
    pub js_heap: usize,
    /// Memory used by malloc
    pub malloc: usize,
    /// Memory used by the engine itself
    pub engine: usize,
    /// Total memory usage
    pub total: usize,
}

impl MemoryUsage {
    pub fn new(js_heap: usize, malloc: usize, engine: usize) -> Self {
        Self {
            js_heap,
            malloc,
            engine,
            total: js_heap + malloc + engine,
        }
    }
}
