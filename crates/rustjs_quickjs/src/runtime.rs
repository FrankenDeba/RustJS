//! QuickJS Runtime wrapper

use rquickjs::Runtime as QRuntime;
use std::sync::{Arc, Mutex};

use rustjs_engine::traits::MemoryUsage;
use rustjs_engine::{JsResult, JsRuntime, RuntimeOptions, RuntimeStats};

/// QuickJS-specific runtime wrapper
pub struct QuickJsRuntime {
    inner: Arc<Mutex<QRuntime>>,
    options: RuntimeOptions,
    stats: RuntimeStats,
}

impl QuickJsRuntime {
    /// Create a new QuickJS runtime
    pub fn new(options: RuntimeOptions) -> JsResult<Self> {
        let runtime = QRuntime::new().map_err(|e| {
            rustjs_engine::JsError::engine(format!("Failed to create QuickJS runtime: {}", e))
        })?;

        if options.memory_limit > 0 {
            runtime.set_memory_limit(options.memory_limit);
        }

        if options.max_stack_size > 0 {
            runtime.set_max_stack_size(options.max_stack_size);
        }

        Ok(Self {
            inner: Arc::new(Mutex::new(runtime)),
            options,
            stats: RuntimeStats::default(),
        })
    }

    /// Get the underlying QuickJS runtime
    pub fn inner(&self) -> Arc<Mutex<QRuntime>> {
        self.inner.clone()
    }
}

impl JsRuntime for QuickJsRuntime {
    fn options(&self) -> &RuntimeOptions {
        &self.options
    }

    fn stats(&self) -> RuntimeStats {
        self.stats.clone()
    }

    fn reset_stats(&mut self) {
        self.stats.reset();
    }

    fn memory_usage(&self) -> MemoryUsage {
        let runtime = self.inner.lock().unwrap();
        let (used, _max) = runtime.memory_usage();
        MemoryUsage::new(used, 0, 0)
    }

    fn set_memory_limit(&mut self, limit: usize) -> JsResult<()> {
        let runtime = self.inner.lock().unwrap();
        runtime.set_memory_limit(limit);
        Ok(())
    }

    fn set_time_limit(&mut self, _limit: u64) -> JsResult<()> {
        Err(rustjs_engine::JsError::NotSupported(
            "Time limits".to_string(),
        ))
    }

    fn gc(&self) -> JsResult<()> {
        let runtime = self.inner.lock().unwrap();
        runtime.gc();
        Ok(())
    }

    fn dispose(&mut self) -> JsResult<()> {
        // Runtime will be dropped
        Ok(())
    }
}
