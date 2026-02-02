//! RustJS Engine Abstraction Layer
//! 
//! This crate provides a unified interface for different JavaScript engines.
//! Currently supports QuickJS and optionally V8.

pub mod context;
pub mod error;
pub mod module;
pub mod runtime;
pub mod script;
pub mod traits;
pub mod value;

pub use context::{JsContext, ContextOptions};
pub use error::{JsError, JsResult};
pub use module::{JsModule, ModuleInfo, ModuleLoader, ModuleOptions, ModuleType};
pub use runtime::{JsRuntime, RuntimeOptions, RuntimeStats};
pub use script::{JsScript, ScriptOptions};
pub use traits::{Engine, EngineFactory, EngineType, MemoryUsage, NativeFunction};
pub use value::{JsValue, ValueType};

use std::sync::Arc;

/// Create a new JavaScript runtime with the specified engine type
pub fn create_runtime(engine_type: EngineType) -> JsResult<Arc<dyn Engine>> {
    match engine_type {
        EngineType::QuickJS => {
            // This will be implemented by rustjs_quickjs
            Err(JsError::EngineNotAvailable("QuickJS".to_string()))
        }
        EngineType::V8 => {
            // This will be implemented by rustjs_v8
            Err(JsError::EngineNotAvailable("V8".to_string()))
        }
    }
}

/// Get the default engine type for this build
pub fn default_engine() -> EngineType {
    EngineType::QuickJS
}

/// Check if a specific engine is available
pub fn is_engine_available(engine_type: EngineType) -> bool {
    match engine_type {
        EngineType::QuickJS => cfg!(feature = "quickjs"),
        EngineType::V8 => cfg!(feature = "v8"),
    }
}
