//! QuickJS Context implementation

use rquickjs::{Context as QContext, Runtime as QRuntime};
use std::sync::{Arc, Mutex};

use rustjs_engine::traits::MemoryUsage;
use rustjs_engine::{ContextOptions, JsContext, JsResult, JsValue};

/// QuickJS Context wrapper
pub struct QuickJsContext {
    id: u64,
    context: QContext,
    runtime: Arc<Mutex<QRuntime>>,
}

impl QuickJsContext {
    /// Create a new QuickJS context
    pub fn new(context: QContext, runtime: Arc<Mutex<QRuntime>>) -> JsResult<Self> {
        use std::sync::atomic::{AtomicU64, Ordering};
        static ID_COUNTER: AtomicU64 = AtomicU64::new(1);

        Ok(Self {
            id: ID_COUNTER.fetch_add(1, Ordering::SeqCst),
            context,
            runtime,
        })
    }

    /// Get the underlying QuickJS context
    pub fn inner(&self) -> &QContext {
        &self.context
    }
}

impl JsContext for QuickJsContext {
    fn id(&self) -> u64 {
        self.id
    }

    fn eval(&self, code: &str, _filename: Option<&str>) -> JsResult<JsValue> {
        self.context.with(|ctx| match ctx.eval(code) {
            Ok(value) => Ok(crate::value::from_quickjs_value(&value)),
            Err(e) => Err(rustjs_engine::JsError::runtime(format!(
                "Eval failed: {:?}",
                e
            ))),
        })
    }

    fn get_global(&self, name: &str) -> JsResult<JsValue> {
        self.context.with(|ctx| {
            let globals = ctx.globals();
            match globals.get::<_, rquickjs::Value>(name) {
                Ok(value) => Ok(crate::value::from_quickjs_value(&value)),
                Err(e) => Err(rustjs_engine::JsError::reference(format!(
                    "Global '{}' not found: {:?}",
                    name, e
                ))),
            }
        })
    }

    fn set_global(&self, name: &str, value: JsValue) -> JsResult<()> {
        self.context.with(|ctx| {
            let qvalue = crate::value::to_quickjs_value(ctx, &value)?;
            let globals = ctx.globals();
            globals.set(name, qvalue).map_err(|e| {
                rustjs_engine::JsError::runtime(format!("Failed to set global: {:?}", e))
            })
        })
    }

    fn delete_global(&self, name: &str) -> JsResult<bool> {
        self.context.with(|ctx| {
            let globals = ctx.globals();
            // QuickJS doesn't have direct delete, we'd need to use JS
            ctx.eval(format!("delete globalThis['{}']", name))
                .map(|v| v.as_bool().unwrap_or(false))
                .map_err(|e| rustjs_engine::JsError::runtime(format!("Delete failed: {:?}", e)))
        })
    }

    fn has_global(&self, name: &str) -> bool {
        self.context.with(|ctx| {
            let globals = ctx.globals();
            globals.get::<_, rquickjs::Value>(name).is_ok()
        })
    }

    fn call(
        &self,
        _func: &JsValue,
        _this: Option<&JsValue>,
        _args: &[JsValue],
    ) -> JsResult<JsValue> {
        // Complex implementation needed
        Err(rustjs_engine::JsError::NotSupported(
            "Function calls".to_string(),
        ))
    }

    fn global_object(&self) -> JsResult<JsValue> {
        self.context.with(|ctx| {
            let globals = ctx.globals();
            Ok(crate::value::from_quickjs_value(&globals.into_value()))
        })
    }

    fn has_exception(&self) -> bool {
        // QuickJS handles exceptions differently
        false
    }

    fn get_exception(&self) -> JsResult<Option<JsValue>> {
        Ok(None)
    }

    fn gc(&self) {
        let runtime = self.runtime.lock().unwrap();
        runtime.gc();
    }

    fn memory_usage(&self) -> MemoryUsage {
        let runtime = self.runtime.lock().unwrap();
        let (used, _) = runtime.memory_usage();
        MemoryUsage::new(used, 0, 0)
    }
}
