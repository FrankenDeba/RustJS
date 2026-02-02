//! JavaScript runtime management

use crate::error::JsResult;
use crate::traits::{EngineType, MemoryUsage};
use std::sync::Arc;

/// Options for creating a JavaScript runtime
#[derive(Debug, Clone)]
pub struct RuntimeOptions {
    /// The engine type to use
    pub engine_type: EngineType,
    /// Enable JIT compilation (if supported by engine)
    pub enable_jit: bool,
    /// Memory limit in bytes (0 = unlimited)
    pub memory_limit: usize,
    /// Time limit for script execution in milliseconds (0 = unlimited)
    pub time_limit: u64,
    /// Maximum stack size in bytes (0 = default)
    pub max_stack_size: usize,
    /// Enable bytecode caching
    pub bytecode_cache: bool,
    /// Enable TypeScript support
    pub typescript: bool,
    /// Enable module support
    pub modules: bool,
    /// Custom engine-specific options
    pub engine_options: Option<serde_json::Value>,
}

impl Default for RuntimeOptions {
    fn default() -> Self {
        Self {
            engine_type: EngineType::QuickJS,
            enable_jit: false,
            memory_limit: 0,
            time_limit: 0,
            max_stack_size: 0,
            bytecode_cache: true,
            typescript: true,
            modules: true,
            engine_options: None,
        }
    }
}

impl RuntimeOptions {
    /// Create default options for QuickJS
    pub fn quickjs() -> Self {
        Self {
            engine_type: EngineType::QuickJS,
            ..Default::default()
        }
    }

    /// Create default options for V8
    pub fn v8() -> Self {
        Self {
            engine_type: EngineType::V8,
            enable_jit: true,
            ..Default::default()
        }
    }

    /// Enable JIT compilation
    pub fn with_jit(mut self, enabled: bool) -> Self {
        self.enable_jit = enabled;
        self
    }

    /// Set memory limit
    pub fn with_memory_limit(mut self, limit: usize) -> Self {
        self.memory_limit = limit;
        self
    }

    /// Set time limit
    pub fn with_time_limit(mut self, limit: u64) -> Self {
        self.time_limit = limit;
        self
    }

    /// Enable/disable bytecode caching
    pub fn with_bytecode_cache(mut self, enabled: bool) -> Self {
        self.bytecode_cache = enabled;
        self
    }

    /// Enable/disable TypeScript
    pub fn with_typescript(mut self, enabled: bool) -> Self {
        self.typescript = enabled;
        self
    }
}

/// Runtime statistics
#[derive(Debug, Clone, Default)]
pub struct RuntimeStats {
    /// Number of scripts executed
    pub scripts_executed: u64,
    /// Number of modules loaded
    pub modules_loaded: u64,
    /// Total execution time in milliseconds
    pub total_execution_time_ms: u64,
    /// Number of JIT compilations
    pub jit_compilations: u64,
    /// Number of garbage collections
    pub garbage_collections: u64,
    /// Cache hits
    pub cache_hits: u64,
    /// Cache misses
    pub cache_misses: u64,
}

impl RuntimeStats {
    /// Get the cache hit rate (0.0 - 1.0)
    pub fn cache_hit_rate(&self) -> f64 {
        let total = self.cache_hits + self.cache_misses;
        if total == 0 {
            0.0
        } else {
            self.cache_hits as f64 / total as f64
        }
    }

    /// Get average execution time per script
    pub fn avg_execution_time_ms(&self) -> f64 {
        if self.scripts_executed == 0 {
            0.0
        } else {
            self.total_execution_time_ms as f64 / self.scripts_executed as f64
        }
    }

    /// Reset all statistics
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

/// JavaScript runtime trait
pub trait JsRuntime: Send + Sync {
    /// Get runtime options
    fn options(&self) -> &RuntimeOptions;

    /// Get runtime statistics
    fn stats(&self) -> RuntimeStats;

    /// Reset runtime statistics
    fn reset_stats(&mut self);

    /// Get memory usage
    fn memory_usage(&self) -> MemoryUsage;

    /// Set memory limit
    fn set_memory_limit(&mut self, limit: usize) -> JsResult<()>;

    /// Set time limit
    fn set_time_limit(&mut self, limit: u64) -> JsResult<()>;

    /// Run garbage collection
    fn gc(&self) -> JsResult<()>;

    /// Dispose the runtime and free resources
    fn dispose(&mut self) -> JsResult<()>;
}
