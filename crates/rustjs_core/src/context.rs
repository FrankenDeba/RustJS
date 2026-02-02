//! Execution context management

use rustjs_engine::JsContext;

/// Execution context handle
pub struct Context {
    inner: Box<dyn JsContext>,
}

/// Handle to a context that can be shared
#[derive(Clone)]
pub struct ContextHandle {
    // Contexts are not typically cloneable, so we'd need to
    // implement a more sophisticated sharing mechanism
}

impl Context {
    /// Create a new context wrapper
    pub fn new(inner: Box<dyn JsContext>) -> Self {
        Self { inner }
    }

    /// Evaluate JavaScript code in this context
    pub fn eval(&self, code: &str) -> crate::error::CoreResult<rustjs_engine::JsValue> {
        self.inner
            .eval(code, None)
            .map_err(|e| crate::error::CoreError::ExecutionError(e.to_string()))
    }

    /// Get a global variable
    pub fn get_global(&self, name: &str) -> crate::error::CoreResult<rustjs_engine::JsValue> {
        self.inner
            .get_global(name)
            .map_err(|e| crate::error::CoreError::ExecutionError(e.to_string()))
    }

    /// Set a global variable
    pub fn set_global(
        &self,
        name: &str,
        value: rustjs_engine::JsValue,
    ) -> crate::error::CoreResult<()> {
        self.inner
            .set_global(name, value)
            .map_err(|e| crate::error::CoreError::ExecutionError(e.to_string()))
    }

    /// Run garbage collection in this context
    pub fn gc(&self) {
        self.inner.gc();
    }

    /// Get context ID
    pub fn id(&self) -> u64 {
        self.inner.id()
    }
}
