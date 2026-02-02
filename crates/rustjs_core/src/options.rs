//! Runtime configuration options

/// Engine type selection
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineType {
    /// QuickJS engine
    QuickJS,
    /// V8 engine
    V8,
}

impl Default for EngineType {
    fn default() -> Self {
        EngineType::QuickJS
    }
}

/// Runtime configuration options
#[derive(Debug, Clone)]
pub struct RuntimeOptions {
    /// JavaScript engine to use
    pub engine_type: EngineType,
    /// Enable JIT compilation (V8 only)
    pub enable_jit: bool,
    /// Memory limit in bytes (0 = unlimited)
    pub memory_limit: usize,
    /// Time limit for script execution in ms (0 = unlimited)
    pub time_limit: u64,
    /// Maximum stack size in bytes (0 = default)
    pub max_stack_size: usize,
    /// Enable bytecode caching
    pub bytecode_cache: bool,
    /// Enable TypeScript support
    pub typescript: bool,
    /// Enable ES modules
    pub modules: bool,
    /// Enable npm compatibility
    pub npm_compat: bool,
}

impl Default for RuntimeOptions {
    fn default() -> Self {
        Self {
            engine_type: EngineType::default(),
            enable_jit: false,
            memory_limit: 0,
            time_limit: 0,
            max_stack_size: 0,
            bytecode_cache: true,
            typescript: true,
            modules: true,
            npm_compat: false,
        }
    }
}

impl RuntimeOptions {
    /// Create options for QuickJS
    pub fn quickjs() -> Self {
        Self {
            engine_type: EngineType::QuickJS,
            ..Default::default()
        }
    }

    /// Create options for V8
    pub fn v8() -> Self {
        Self {
            engine_type: EngineType::V8,
            enable_jit: true,
            ..Default::default()
        }
    }

    /// Enable JIT
    pub fn with_jit(mut self, enabled: bool) -> Self {
        self.enable_jit = enabled;
        self
    }

    /// Set memory limit
    pub fn with_memory_limit(mut self, limit: usize) -> Self {
        self.memory_limit = limit;
        self
    }

    /// Set time limit
    pub fn with_time_limit(mut self, limit: u64) -> Self {
        self.time_limit = limit;
        self
    }

    /// Enable/disable TypeScript
    pub fn with_typescript(mut self, enabled: bool) -> Self {
        self.typescript = enabled;
        self
    }

    /// Enable/disable modules
    pub fn with_modules(mut self, enabled: bool) -> Self {
        self.modules = enabled;
        self
    }

    /// Enable npm compatibility
    pub fn with_npm_compat(mut self, enabled: bool) -> Self {
        self.npm_compat = enabled;
        self
    }
}

impl From<RuntimeOptions> for rustjs_engine::RuntimeOptions {
    fn from(opts: RuntimeOptions) -> Self {
        Self {
            engine_type: match opts.engine_type {
                EngineType::QuickJS => rustjs_engine::EngineType::QuickJS,
                EngineType::V8 => rustjs_engine::EngineType::V8,
            },
            enable_jit: opts.enable_jit,
            memory_limit: opts.memory_limit,
            time_limit: opts.time_limit,
            max_stack_size: opts.max_stack_size,
            bytecode_cache: opts.bytecode_cache,
            typescript: opts.typescript,
            modules: opts.modules,
            engine_options: None,
        }
    }
}
