//! Value conversion between QuickJS and Rust

use rquickjs::{Ctx, Value};
use std::collections::HashMap;

use rustjs_engine::JsValue;

/// Convert a QuickJS Value to JsValue
pub fn from_quickjs_value(value: &Value) -> JsValue {
    if value.is_undefined() {
        JsValue::Undefined
    } else if value.is_null() {
        JsValue::Null
    } else if let Ok(b) = value.as_bool() {
        JsValue::Boolean(b)
    } else if let Ok(n) = value.as_float() {
        JsValue::Number(n)
    } else if let Ok(s) = value.as_string() {
        JsValue::String(s.to_string().unwrap_or_default())
    } else if value.is_array() {
        // Array handling requires iteration
        JsValue::Array(vec![])
    } else if value.is_object() {
        // Object handling requires property iteration
        JsValue::Object(HashMap::new())
    } else if value.is_function() {
        JsValue::Function {
            name: None,
            arity: 0,
        }
    } else {
        JsValue::Undefined
    }
}

/// Convert a JsValue to QuickJS Value
pub fn to_quickjs_value<'js>(
    ctx: Ctx<'js>,
    value: &JsValue,
) -> rustjs_engine::JsResult<Value<'js>> {
    match value {
        JsValue::Undefined => Ok(Value::new_undefined(ctx)),
        JsValue::Null => Ok(Value::new_null(ctx)),
        JsValue::Boolean(b) => Ok(Value::new_bool(ctx, *b)),
        JsValue::Number(n) => Ok(Value::new_float(ctx, *n)),
        JsValue::String(s) => Value::new_string(ctx, s.as_str()).map_err(|e| {
            rustjs_engine::JsError::runtime(format!("String conversion failed: {:?}", e))
        }),
        JsValue::BigInt(i) => Ok(Value::new_float(ctx, *i as f64)),
        _ => Err(rustjs_engine::JsError::NotSupported(format!(
            "Conversion for {:?}",
            value
        ))),
    }
}
