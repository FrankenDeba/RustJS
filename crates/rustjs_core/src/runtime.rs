//! Main Runtime implementation

use std::sync::Arc;
use tokio::sync::RwLock;

use rustjs_engine::{Engine, JsValue, JsScript, JsResult, RuntimeOptions, RuntimeStats};

use crate::error::{CoreError, CoreResult};
use crate::context::Context;
use crate::options::EngineType;

/// Main Runtime struct
pub struct Runtime {
    engine: Arc<dyn Engine>,
    options: RuntimeOptions,
}

/// Handle to a runtime that can be shared across threads
#[derive(Clone)]
pub struct RuntimeHandle {
    engine: Arc<dyn Engine>,
}

impl Runtime {
    /// Create a new runtime with the specified options
    pub async fn new(options: crate::options::RuntimeOptions) -> CoreResult<Self> {
        let engine = create_engine(options.engine_type, options.clone().into()).await?;
        
        Ok(Self {
            engine,
            options: options.into(),
        })
    }
    
    /// Create a new runtime with default options
    pub async fn default() -> CoreResult<Self> {
        Self::new(crate::options::RuntimeOptions::default()).await
    }
    
    /// Get a handle to this runtime
    pub fn handle(&self) -> RuntimeHandle {
        RuntimeHandle {
            engine: self.engine.clone(),
        }
    }
    
    /// Execute JavaScript code
    pub async fn execute(&self, code: &str) -> CoreResult<JsValue> {
        let script = JsScript::new(code);
        self.engine.execute_script(&script).await
            .map_err(|e| CoreError::ExecutionError(e.to_string()))
    }
    
    /// Execute JavaScript code synchronously
    pub fn execute_sync(&self, code: &str) -> CoreResult<JsValue> {
        let script = JsScript::new(code);
        self.engine.execute_script_sync(&script)
            .map_err(|e| CoreError::ExecutionError(e.to_string()))
    }
    
    /// Execute a JavaScript file
    pub async fn execute_file(&self, path: &str) -> CoreResult<JsValue> {
        let source = tokio::fs::read_to_string(path).await
            .map_err(|e| CoreError::IoError(e.to_string()))?;
        self.execute(&source).await
    }
    
    /// Create a new execution context
    pub fn create_context(&self) -> CoreResult<Context> {
        let ctx = self.engine.create_context()
            .map_err(|e| CoreError::ExecutionError(e.to_string()))?;
        Ok(Context::new(ctx))
    }
    
    /// Get runtime statistics
    pub fn stats(&self) -> RuntimeStats {
        self.engine.stats()
    }
    
    /// Reset runtime statistics
    pub fn reset_stats(&self) {
        self.engine.reset_stats();
    }
    
    /// Get memory usage
    pub fn memory_usage(&self) -> rustjs_engine::MemoryUsage {
        self.engine.memory_usage()
    }
    
    /// Run garbage collection
    pub fn gc(&self) -> CoreResult<()> {
        self.engine.gc()
            .map_err(|e| CoreError::ExecutionError(e.to_string()))
    }
    
    /// Dispose the runtime
    pub fn dispose(self) -> CoreResult<()> {
        self.engine.dispose()
            .map_err(|e| CoreError::ExecutionError(e.to_string()))
    }
}

impl RuntimeHandle {
    /// Execute JavaScript code
    pub async fn execute(&self, code: &str) -> CoreResult<JsValue> {
        let script = JsScript::new(code);
        self.engine.execute_script(&script).await
            .map_err(|e| CoreError::ExecutionError(e.to_string()))
    }
    
    /// Get runtime statistics
    pub fn stats(&self) -> RuntimeStats {
        self.engine.stats()
    }
}

/// Create an engine based on the engine type
async fn create_engine(engine_type: EngineType, options: RuntimeOptions) -> CoreResult<Arc<dyn Engine>> {
    match engine_type {
        EngineType::QuickJS => {
            let engine = rustjs_quickjs::QuickJsEngine::new(options)
                .map_err(|e| CoreError::EngineError(format!("QuickJS init failed: {}", e)))?;
            Ok(Arc::new(engine))
        }
        EngineType::V8 => {
            Err(CoreError::EngineError("V8 engine not available".to_string()))
        }
    }
}
