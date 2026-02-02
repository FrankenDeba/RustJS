//! Async runtime implementation

use tokio::runtime::Runtime as TokioRuntime;

/// Async runtime wrapper
pub struct AsyncRuntime {
    runtime: TokioRuntime,
}

impl AsyncRuntime {
    /// Create a new async runtime
    pub fn new() -> Self {
        Self {
            runtime: TokioRuntime::new().unwrap(),
        }
    }
}
