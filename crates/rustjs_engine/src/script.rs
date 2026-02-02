//! JavaScript script handling

/// Options for script execution
#[derive(Debug, Clone)]
pub struct ScriptOptions {
    /// Script filename (for error reporting)
    pub filename: Option<String>,
    /// Line offset (for eval)
    pub line_offset: u32,
    /// Column offset (for eval)
    pub column_offset: u32,
    /// Enable strict mode
    pub strict_mode: bool,
    /// Is this a module
    pub is_module: bool,
    /// Module URL (for modules)
    pub module_url: Option<String>,
}

impl Default for ScriptOptions {
    fn default() -> Self {
        Self {
            filename: None,
            line_offset: 0,
            column_offset: 0,
            strict_mode: false,
            is_module: false,
            module_url: None,
        }
    }
}

impl ScriptOptions {
    /// Create options for a script file
    pub fn for_file(filename: impl Into<String>) -> Self {
        Self {
            filename: Some(filename.into()),
            ..Default::default()
        }
    }

    /// Create options for a module
    pub fn for_module(url: impl Into<String>) -> Self {
        Self {
            is_module: true,
            module_url: Some(url.into()),
            ..Default::default()
        }
    }

    /// Enable strict mode
    pub fn with_strict_mode(mut self, enabled: bool) -> Self {
        self.strict_mode = enabled;
        self
    }

    /// Set line offset
    pub fn with_line_offset(mut self, offset: u32) -> Self {
        self.line_offset = offset;
        self
    }
}

/// Represents a JavaScript script
#[derive(Debug, Clone)]
pub struct JsScript {
    /// Script source code
    pub source: String,
    /// Execution options
    pub options: ScriptOptions,
    /// Precompiled bytecode (if available)
    pub bytecode: Option<Vec<u8>>,
    /// Script hash for caching
    pub hash: Option<String>,
}

impl JsScript {
    /// Create a new script from source code
    pub fn new(source: impl Into<String>) -> Self {
        Self {
            source: source.into(),
            options: ScriptOptions::default(),
            bytecode: None,
            hash: None,
        }
    }

    /// Create a script from source with options
    pub fn with_options(source: impl Into<String>, options: ScriptOptions) -> Self {
        Self {
            source: source.into(),
            options,
            bytecode: None,
            hash: None,
        }
    }

    /// Create a script from a file
    pub fn from_file(source: impl Into<String>, filename: impl Into<String>) -> Self {
        Self {
            source: source.into(),
            options: ScriptOptions::for_file(filename),
            bytecode: None,
            hash: None,
        }
    }

    /// Create a script with precompiled bytecode
    pub fn with_bytecode(source: impl Into<String>, bytecode: Vec<u8>) -> Self {
        Self {
            source: source.into(),
            options: ScriptOptions::default(),
            bytecode: Some(bytecode),
            hash: None,
        }
    }

    /// Set the source hash for caching
    pub fn with_hash(mut self, hash: impl Into<String>) -> Self {
        self.hash = Some(hash.into());
        self
    }

    /// Calculate source hash (for caching)
    pub fn calculate_hash(&self) -> String {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        let mut hasher = DefaultHasher::new();
        self.source.hash(&mut hasher);
        self.options.filename.hash(&mut hasher);
        format!("{:x}", hasher.finish())
    }

    /// Check if this script has precompiled bytecode
    pub fn has_bytecode(&self) -> bool {
        self.bytecode.is_some()
    }

    /// Get the bytecode if available
    pub fn bytecode(&self) -> Option<&[u8]> {
        self.bytecode.as_deref()
    }

    /// Get the filename
    pub fn filename(&self) -> Option<&str> {
        self.options.filename.as_deref()
    }

    /// Check if this is a module
    pub fn is_module(&self) -> bool {
        self.options.is_module
    }
}

impl From<&str> for JsScript {
    fn from(source: &str) -> Self {
        Self::new(source)
    }
}

impl From<String> for JsScript {
    fn from(source: String) -> Self {
        Self::new(source)
    }
}
