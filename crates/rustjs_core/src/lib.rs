//! Simple RustJS Core Runtime
//!
//! A minimal working JavaScript runtime using QuickJS

use rustjs_quickjs::QuickJsRuntime;

pub struct Runtime {
    engine: QuickJsRuntime,
}

impl Runtime {
    pub fn new() -> anyhow::Result<Self> {
        Ok(Self {
            engine: QuickJsRuntime::new()?,
        })
    }

    pub fn execute(&self, code: &str) -> anyhow::Result<String> {
        self.engine.execute(code)
    }

    pub fn eval(&self, code: &str) -> anyhow::Result<String> {
        self.engine.eval(code)
    }
}

pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
