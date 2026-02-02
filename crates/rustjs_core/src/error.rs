//! Error types for rustjs_core

use thiserror::Error;

/// Result type for core operations
pub type CoreResult<T> = Result<T, CoreError>;

/// Error types for the core runtime
#[derive(Error, Debug)]
pub enum CoreError {
    #[error("Engine error: {0}")]
    EngineError(String),

    #[error("Execution error: {0}")]
    ExecutionError(String),

    #[error("IO error: {0}")]
    IoError(String),

    #[error("Module error: {0}")]
    ModuleError(String),

    #[error("TypeScript error: {0}")]
    TypeScriptError(String),

    #[error("Not supported: {0}")]
    NotSupported(String),

    #[error("Initialization error: {0}")]
    InitializationError(String),

    #[error("Configuration error: {0}")]
    ConfigurationError(String),

    #[error("Timeout")]
    Timeout,

    #[error("Out of memory")]
    OutOfMemory,

    #[error("Internal error: {0}")]
    InternalError(String),
}

impl CoreError {
    /// Create an engine error
    pub fn engine(msg: impl Into<String>) -> Self {
        CoreError::EngineError(msg.into())
    }

    /// Create an execution error
    pub fn execution(msg: impl Into<String>) -> Self {
        CoreError::ExecutionError(msg.into())
    }

    /// Create an IO error
    pub fn io(msg: impl Into<String>) -> Self {
        CoreError::IoError(msg.into())
    }
}
