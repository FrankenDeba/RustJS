//! Error types for the JS engine abstraction layer

use std::fmt;
use thiserror::Error;

/// Result type alias for JS engine operations
pub type JsResult<T> = Result<T, JsError>;

/// Error types for JavaScript engine operations
#[derive(Error, Debug, Clone)]
pub enum JsError {
    #[error("Engine error: {0}")]
    EngineError(String),

    #[error("Engine not available: {0}")]
    EngineNotAvailable(String),

    #[error("Syntax error: {0}")]
    SyntaxError(String),

    #[error("Runtime error: {0}")]
    RuntimeError(String),

    #[error("Type error: {0}")]
    TypeError(String),

    #[error("Reference error: {0}")]
    ReferenceError(String),

    #[error("Range error: {0}")]
    RangeError(String),

    #[error("Module not found: {0}")]
    ModuleNotFound(String),

    #[error("Module evaluation failed: {0}")]
    ModuleEvaluationFailed(String),

    #[error("Serialization error: {0}")]
    SerializationError(String),

    #[error("Deserialization error: {0}")]
    DeserializationError(String),

    #[error("Not supported: {0}")]
    NotSupported(String),

    #[error("Out of memory")]
    OutOfMemory,

    #[error("Stack overflow")]
    StackOverflow,

    #[error("Timeout")]
    Timeout,

    #[error("Internal error: {0}")]
    InternalError(String),
}

impl JsError {
    /// Create a new engine error
    pub fn engine(msg: impl Into<String>) -> Self {
        JsError::EngineError(msg.into())
    }

    /// Create a new syntax error
    pub fn syntax(msg: impl Into<String>) -> Self {
        JsError::SyntaxError(msg.into())
    }

    /// Create a new runtime error
    pub fn runtime(msg: impl Into<String>) -> Self {
        JsError::RuntimeError(msg.into())
    }

    /// Create a new type error
    pub fn type_error(msg: impl Into<String>) -> Self {
        JsError::TypeError(msg.into())
    }

    /// Create a new reference error
    pub fn reference(msg: impl Into<String>) -> Self {
        JsError::ReferenceError(msg.into())
    }
}

/// Error location in source code
#[derive(Debug, Clone)]
pub struct ErrorLocation {
    pub line: u32,
    pub column: u32,
    pub filename: Option<String>,
}

impl ErrorLocation {
    pub fn new(line: u32, column: u32) -> Self {
        Self {
            line,
            column,
            filename: None,
        }
    }

    pub fn with_filename(mut self, filename: impl Into<String>) -> Self {
        self.filename = Some(filename.into());
        self
    }
}

impl fmt::Display for ErrorLocation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(ref filename) = self.filename {
            write!(f, "{}:{}:{}", filename, self.line, self.column)
        } else {
            write!(f, "{}:{}", self.line, self.column)
        }
    }
}
