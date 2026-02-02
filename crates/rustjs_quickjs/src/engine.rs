//! QuickJS Engine Implementation

use async_trait::async_trait;
use rquickjs::{Context, Runtime as QRuntime};
use rquickjs::function::Func;
use std::sync::{Arc, Mutex};

use rustjs_engine::{
    Engine, EngineType, JsContext, JsResult, JsScript, JsValue, ModuleLoader,
    RuntimeOptions, RuntimeStats,
};
use rustjs_engine::traits::{MemoryUsage, NativeFunction};

use crate::context::QuickJsContext;
use crate::runtime::QuickJsRuntime;

/// QuickJS Engine implementation
pub struct QuickJsEngine {
    runtime: Arc<Mutex<QRuntime>>,
    options: RuntimeOptions,
    stats: Arc<Mutex<RuntimeStats>>,
}

impl QuickJsEngine {
    /// Create a new QuickJS engine
    pub fn new(options: RuntimeOptions) -> JsResult<Self> {
        let runtime = QRuntime::new().map_err(|e| {
            rustjs_engine::JsError::engine(format!("Failed to create QuickJS runtime: {}", e))
        })?;
        
        // Configure memory limit
        if options.memory_limit > 0 {
            runtime.set_memory_limit(options.memory_limit);
        }
        
        // Configure max stack size
        if options.max_stack_size > 0 {
            runtime.set_max_stack_size(options.max_stack_size);
        }
        
        Ok(Self {
            runtime: Arc::new(Mutex::new(runtime)),
            options,
            stats: Arc::new(Mutex::new(RuntimeStats::default())),
        })
    }
    
    /// Get the underlying QuickJS runtime
    pub fn runtime(&self) -> Arc<Mutex<QRuntime>> {
        self.runtime.clone()
    }
    
    /// Create a new context with built-in bindings
    fn create_context_with_bindings(&self) -> JsResult<Context> {
        let context = Context::full(&self.runtime.lock().unwrap()).map_err(|e| {
            rustjs_engine::JsError::engine(format!("Failed to create context: {}", e))
        })?;
        
        // Add console binding
        context.with(|ctx| {
            let console = rquickjs::Object::new(ctx.clone()).unwrap();
            console.set("log", Func::new(|msg: String| {
                println!("{}", msg);
            })).unwrap();
            ctx.globals().set("console", console).unwrap();
        });
        
        Ok(context)
    }
}

#[async_trait]
impl Engine for QuickJsEngine {
    fn engine_type(&self) -> EngineType {
        EngineType::QuickJS
    }
    
    fn version(&self) -> &str {
        crate::version()
    }
    
    fn stats(&self) -> RuntimeStats {
        self.stats.lock().unwrap().clone()
    }
    
    fn reset_stats(&self) {
        self.stats.lock().unwrap().reset();
    }
    
    async fn execute_script(&self, script: &JsScript) -> JsResult<JsValue> {
        self.execute_script_sync(script)
    }
    
    fn execute_script_sync(&self, script: &JsScript) -> JsResult<JsValue> {
        let context = self.create_context_with_bindings()?;
        
        let result = context.with(|ctx| {
            let result = if let Some(bytecode) = script.bytecode() {
                // Execute bytecode if available
                ctx.eval_binary(bytecode)
            } else {
                // Execute source code
                ctx.eval(script.source.as_str())
            };
            
            match result {
                Ok(value) => {
                    // Convert QuickJS value to JsValue
                    Ok(crate::value::from_quickjs_value(&value))
                }
                Err(e) => {
                    Err(rustjs_engine::JsError::runtime(format!("Execution failed: {:?}", e)))
                }
            }
        });
        
        // Update stats
        self.stats.lock().unwrap().scripts_executed += 1;
        
        result
    }
    
    fn create_context(&self) -> JsResult<Box<dyn JsContext>> {
        let context = self.create_context_with_bindings()?;
        let ctx = QuickJsContext::new(context, self.runtime.clone())?;
        Ok(Box::new(ctx))
    }
    
    async fn eval_module(&self, _specifier: &str, _source: &str, _loader: Arc<dyn ModuleLoader>) -> JsResult<JsValue> {
        // Module support requires more complex implementation
        Err(rustjs_engine::JsError::NotSupported("Module evaluation".to_string()))
    }
    
    async fn call_function(&self, _name: &str, _args: Vec<JsValue>) -> JsResult<JsValue> {
        Err(rustjs_engine::JsError::NotSupported("Function calls".to_string()))
    }
    
    fn get_global(&self, _name: &str) -> JsResult<JsValue> {
        Err(rustjs_engine::JsError::NotSupported("Global access".to_string()))
    }
    
    fn set_global(&self, _name: &str, _value: JsValue) -> JsResult<()> {
        Err(rustjs_engine::JsError::NotSupported("Global access".to_string()))
    }
    
    fn register_function(&self, _name: &str, _func: NativeFunction) -> JsResult<()> {
        Err(rustjs_engine::JsError::NotSupported("Function registration".to_string()))
    }
    
    fn set_jit_enabled(&self, _enabled: bool) -> JsResult<()> {
        // QuickJS doesn't support JIT
        Err(rustjs_engine::JsError::NotSupported("JIT".to_string()))
    }
    
    fn is_jit_enabled(&self) -> bool {
        false
    }
    
    fn compile_to_bytecode(&self, script: &JsScript) -> JsResult<Vec<u8>> {
        let runtime = self.runtime.lock().unwrap();
        runtime.compile(&script.source).map_err(|e| {
            rustjs_engine::JsError::runtime(format!("Compilation failed: {:?}", e))
        })
    }
    
    fn execute_bytecode(&self, bytecode: &[u8]) -> JsResult<JsValue> {
        let context = self.create_context_with_bindings()?;
        
        let result = context.with(|ctx| {
            match ctx.eval_binary(bytecode) {
                Ok(value) => Ok(crate::value::from_quickjs_value(&value)),
                Err(e) => Err(rustjs_engine::JsError::runtime(format!("Bytecode execution failed: {:?}", e))),
            }
        });
        
        self.stats.lock().unwrap().scripts_executed += 1;
        result
    }
    
    fn gc(&self) -> JsResult<()> {
        let runtime = self.runtime.lock().unwrap();
        runtime.gc();
        self.stats.lock().unwrap().garbage_collections += 1;
        Ok(())
    }
    
    fn memory_usage(&self) -> MemoryUsage {
        let runtime = self.runtime.lock().unwrap();
        let (used, max) = runtime.memory_usage();
        MemoryUsage::new(used, 0, 0)
    }
    
    fn set_memory_limit(&self, limit: usize) -> JsResult<()> {
        let runtime = self.runtime.lock().unwrap();
        runtime.set_memory_limit(limit);
        Ok(())
    }
    
    fn set_time_limit(&self, limit: u64) -> JsResult<()> {
        // QuickJS doesn't support time limits directly
        Err(rustjs_engine::JsError::NotSupported("Time limits".to_string()))
    }
    
    fn has_exception(&self) -> bool {
        false
    }
    
    fn get_exception(&self) -> JsResult<Option<JsValue>> {
        Ok(None)
    }
    
    fn dispose(&self) -> JsResult<()> {
        // Runtime will be dropped naturally
        Ok(())
    }
}
