//! Simplified QuickJS integration for RustJS
//! Single-threaded version that works with rquickjs 0.11

use rquickjs::function::{Func, Rest};
use rquickjs::{Context, Runtime, Value};

pub mod fs;
pub mod http;
pub mod modules;
pub mod typescript;

pub struct QuickJsRuntime {
    #[allow(dead_code)]
    runtime: Runtime,
    context: Context,
}

impl QuickJsRuntime {
    pub fn new() -> anyhow::Result<Self> {
        let runtime =
            Runtime::new().map_err(|e| anyhow::anyhow!("Failed to create runtime: {:?}", e))?;
        let context = Context::full(&runtime)
            .map_err(|e| anyhow::anyhow!("Failed to create context: {:?}", e))?;

        // Setup console object
        Self::setup_console(&context);

        // Setup fs object
        Self::setup_fs(&context);

        Ok(Self { runtime, context })
    }

    fn setup_fs(context: &Context) {
        context.with(|ctx| {
            let fs = rquickjs::Object::new(ctx.clone()).unwrap();

            // fs.readFileSync
            fs.set(
                "readFileSync",
                Func::new(|path: String| match crate::fs::read_file_sync(&path) {
                    Ok(content) => content,
                    Err(e) => {
                        eprintln!("Error reading file: {}", e);
                        String::new()
                    }
                }),
            )
            .unwrap();

            // fs.writeFileSync
            fs.set(
                "writeFileSync",
                Func::new(|path: String, content: String| {
                    match crate::fs::write_file_sync(&path, &content) {
                        Ok(_) => true,
                        Err(e) => {
                            eprintln!("Error writing file: {}", e);
                            false
                        }
                    }
                }),
            )
            .unwrap();

            // fs.existsSync
            fs.set(
                "existsSync",
                Func::new(|path: String| crate::fs::exists(&path)),
            )
            .unwrap();

            // fs.mkdirSync
            fs.set(
                "mkdirSync",
                Func::new(|path: String| match crate::fs::mkdir_sync(&path) {
                    Ok(_) => true,
                    Err(e) => {
                        eprintln!("Error creating directory: {}", e);
                        false
                    }
                }),
            )
            .unwrap();

            ctx.globals().set("fs", fs).unwrap();
        });
    }

    fn setup_console(context: &Context) {
        context.with(|ctx| {
            let console = rquickjs::Object::new(ctx.clone()).unwrap();

            // console.log
            console
                .set(
                    "log",
                    Func::new(|args: Rest<Value>| {
                        let parts: Vec<String> = args
                            .0
                            .iter()
                            .map(|v| {
                                if v.is_undefined() {
                                    "undefined".to_string()
                                } else if v.is_null() {
                                    "null".to_string()
                                } else if let Ok(s) = v.get::<String>() {
                                    s
                                } else if let Ok(b) = v.get::<bool>() {
                                    b.to_string()
                                } else if let Ok(n) = v.get::<f64>() {
                                    n.to_string()
                                } else {
                                    format!("{:?}", v)
                                }
                            })
                            .collect();
                        println!("{}", parts.join(" "));
                    }),
                )
                .unwrap();

            // console.error
            console
                .set(
                    "error",
                    Func::new(|args: Rest<Value>| {
                        let parts: Vec<String> = args
                            .0
                            .iter()
                            .map(|v| {
                                if v.is_undefined() {
                                    "undefined".to_string()
                                } else if v.is_null() {
                                    "null".to_string()
                                } else if let Ok(s) = v.get::<String>() {
                                    s
                                } else if let Ok(b) = v.get::<bool>() {
                                    b.to_string()
                                } else if let Ok(n) = v.get::<f64>() {
                                    n.to_string()
                                } else {
                                    format!("{:?}", v)
                                }
                            })
                            .collect();
                        eprintln!("{}", parts.join(" "));
                    }),
                )
                .unwrap();

            // console.warn
            console
                .set(
                    "warn",
                    Func::new(|args: Rest<Value>| {
                        let parts: Vec<String> = args
                            .0
                            .iter()
                            .map(|v| {
                                if v.is_undefined() {
                                    "undefined".to_string()
                                } else if v.is_null() {
                                    "null".to_string()
                                } else if let Ok(s) = v.get::<String>() {
                                    s
                                } else if let Ok(b) = v.get::<bool>() {
                                    b.to_string()
                                } else if let Ok(n) = v.get::<f64>() {
                                    n.to_string()
                                } else {
                                    format!("{:?}", v)
                                }
                            })
                            .collect();
                        eprintln!("Warning: {}", parts.join(" "));
                    }),
                )
                .unwrap();

            // console.info
            console
                .set(
                    "info",
                    Func::new(|args: Rest<Value>| {
                        let parts: Vec<String> = args
                            .0
                            .iter()
                            .map(|v| {
                                if v.is_undefined() {
                                    "undefined".to_string()
                                } else if v.is_null() {
                                    "null".to_string()
                                } else if let Ok(s) = v.get::<String>() {
                                    s
                                } else if let Ok(b) = v.get::<bool>() {
                                    b.to_string()
                                } else if let Ok(n) = v.get::<f64>() {
                                    n.to_string()
                                } else {
                                    format!("{:?}", v)
                                }
                            })
                            .collect();
                        println!("{}", parts.join(" "));
                    }),
                )
                .unwrap();

            ctx.globals().set("console", console).unwrap();
        });
    }

    pub fn execute(&self, code: &str) -> anyhow::Result<String> {
        self.context.with(|ctx| {
            let result: Result<rquickjs::Value, _> = ctx.eval(code);
            match result {
                Ok(value) => {
                    // Try to convert to string
                    if value.is_undefined() {
                        Ok("undefined".to_string())
                    } else if value.is_null() {
                        Ok("null".to_string())
                    } else if let Ok(b) = value.get::<bool>() {
                        Ok(b.to_string())
                    } else if let Ok(n) = value.get::<f64>() {
                        Ok(n.to_string())
                    } else if let Ok(s) = value.get::<String>() {
                        Ok(s)
                    } else {
                        Ok(format!("{:?}", value))
                    }
                }
                Err(e) => Err(anyhow::anyhow!("Execution error: {:?}", e)),
            }
        })
    }

    pub fn eval(&self, code: &str) -> anyhow::Result<String> {
        self.execute(code)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_arithmetic() {
        let rt = QuickJsRuntime::new().unwrap();
        let result = rt.execute("2 + 2").unwrap();
        assert_eq!(result, "4");
    }

    #[test]
    fn test_string_concatenation() {
        let rt = QuickJsRuntime::new().unwrap();
        let result = rt.execute("'Hello' + ' ' + 'World'").unwrap();
        assert_eq!(result, "Hello World");
    }

    #[test]
    fn test_undefined() {
        let rt = QuickJsRuntime::new().unwrap();
        let result = rt.execute("undefined").unwrap();
        assert_eq!(result, "undefined");
    }

    #[test]
    fn test_null() {
        let rt = QuickJsRuntime::new().unwrap();
        let result = rt.execute("null").unwrap();
        assert_eq!(result, "null");
    }

    #[test]
    fn test_boolean_true() {
        let rt = QuickJsRuntime::new().unwrap();
        let result = rt.execute("true").unwrap();
        assert_eq!(result, "true");
    }

    #[test]
    fn test_boolean_false() {
        let rt = QuickJsRuntime::new().unwrap();
        let result = rt.execute("false").unwrap();
        assert_eq!(result, "false");
    }

    #[test]
    fn test_variable_assignment() {
        let rt = QuickJsRuntime::new().unwrap();
        let result = rt.execute("let x = 42; x").unwrap();
        assert_eq!(result, "42");
    }

    #[test]
    fn test_function_call() {
        let rt = QuickJsRuntime::new().unwrap();
        let result = rt
            .execute("function add(a, b) { return a + b; } add(3, 4)")
            .unwrap();
        assert_eq!(result, "7");
    }

    #[test]
    fn test_array_creation() {
        let rt = QuickJsRuntime::new().unwrap();
        let result = rt.execute("[1, 2, 3]").unwrap();
        assert!(!result.is_empty());
    }

    #[test]
    fn test_object_creation() {
        let rt = QuickJsRuntime::new().unwrap();
        let result = rt.execute("({x: 1, y: 2})").unwrap();
        assert!(!result.is_empty());
    }

    #[test]
    fn test_array_map() {
        let rt = QuickJsRuntime::new().unwrap();
        let result = rt.execute("[1, 2, 3].map(x => x * 2)").unwrap();
        assert!(!result.is_empty());
    }

    #[test]
    fn test_array_reduce() {
        let rt = QuickJsRuntime::new().unwrap();
        let result = rt
            .execute("[1, 2, 3, 4, 5].reduce((a, b) => a + b, 0)")
            .unwrap();
        assert_eq!(result, "15");
    }

    #[test]
    fn test_nested_expressions() {
        let rt = QuickJsRuntime::new().unwrap();
        let result = rt
            .execute("let a = 1; let b = 2; let c = 3; a + b * c")
            .unwrap();
        assert_eq!(result, "7");
    }

    #[test]
    fn test_negative_numbers() {
        let rt = QuickJsRuntime::new().unwrap();
        let result = rt.execute("-5 + 3").unwrap();
        assert_eq!(result, "-2");
    }

    #[test]
    fn test_floating_point() {
        let rt = QuickJsRuntime::new().unwrap();
        let result = rt.execute("0.1 + 0.2").unwrap();
        assert!(result.starts_with("0.3") || result.contains("300000000"));
    }

    #[test]
    fn test_comparison_operators() {
        let rt = QuickJsRuntime::new().unwrap();
        assert_eq!(rt.execute("5 > 3").unwrap(), "true");
        assert_eq!(rt.execute("3 > 5").unwrap(), "false");
        assert_eq!(rt.execute("5 == 5").unwrap(), "true");
        assert_eq!(rt.execute("5 != 3").unwrap(), "true");
    }

    #[test]
    fn test_logical_operators() {
        let rt = QuickJsRuntime::new().unwrap();
        assert_eq!(rt.execute("true && true").unwrap(), "true");
        assert_eq!(rt.execute("true && false").unwrap(), "false");
        assert_eq!(rt.execute("true || false").unwrap(), "true");
        assert_eq!(rt.execute("!true").unwrap(), "false");
    }

    #[test]
    fn test_template_literals() {
        let rt = QuickJsRuntime::new().unwrap();
        let result = rt.execute("`Hello ${1 + 1}`").unwrap();
        assert_eq!(result, "Hello 2");
    }

    #[test]
    fn test_arrow_functions() {
        let rt = QuickJsRuntime::new().unwrap();
        let result = rt.execute("const f = x => x * x; f(5)").unwrap();
        assert_eq!(result, "25");
    }

    #[test]
    fn test_string_methods() {
        let rt = QuickJsRuntime::new().unwrap();
        let result = rt.execute("'hello'.toUpperCase()").unwrap();
        assert_eq!(result, "HELLO");
    }

    #[test]
    fn test_math_functions() {
        let rt = QuickJsRuntime::new().unwrap();
        let result = rt.execute("Math.max(1, 5, 3)").unwrap();
        assert_eq!(result, "5");
    }

    #[test]
    fn test_console_log_exists() {
        let rt = QuickJsRuntime::new().unwrap();
        // console.log exists and works
        let result = rt.execute("typeof console").unwrap();
        assert_eq!(result, "object");

        let result = rt.execute("typeof console.log").unwrap();
        assert_eq!(result, "function");
    }

    #[test]
    fn test_console_methods_exist() {
        let rt = QuickJsRuntime::new().unwrap();

        // Check all console methods exist
        assert_eq!(rt.execute("typeof console.error").unwrap(), "function");
        assert_eq!(rt.execute("typeof console.warn").unwrap(), "function");
        assert_eq!(rt.execute("typeof console.info").unwrap(), "function");
    }

    #[test]
    fn test_console_log_single_arg() {
        let rt = QuickJsRuntime::new().unwrap();
        // This should not panic and should return undefined
        let result = rt.execute("console.log('test'); undefined").unwrap();
        assert_eq!(result, "undefined");
    }

    #[test]
    fn test_console_log_multiple_args() {
        let rt = QuickJsRuntime::new().unwrap();
        // Multiple arguments
        let result = rt.execute("console.log('a', 'b', 123); 'done'").unwrap();
        assert_eq!(result, "done");
    }
}
