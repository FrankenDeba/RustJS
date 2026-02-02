//! Module loader implementation

use rustjs_engine::{JsModule, JsResult, ModuleLoader};

/// Default module loader
pub struct DefaultLoader;

impl DefaultLoader {
    pub fn new() -> Self {
        Self
    }
}
