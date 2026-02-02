//! JavaScript value abstraction

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// JavaScript value types
#[derive(Debug, Clone, PartialEq)]
pub enum JsValue {
    Undefined,
    Null,
    Boolean(bool),
    Number(f64),
    String(String),
    Symbol(String),
    BigInt(i64),
    Object(HashMap<String, JsValue>),
    Array(Vec<JsValue>),
    Function { name: Option<String>, arity: u32 },
    Promise,
    External(usize), // Pointer to external Rust data
}

/// JavaScript value type enum (without the value)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValueType {
    Undefined,
    Null,
    Boolean,
    Number,
    String,
    Symbol,
    BigInt,
    Object,
    Array,
    Function,
    Promise,
    External,
}

impl JsValue {
    /// Get the type of this value
    pub fn value_type(&self) -> ValueType {
        match self {
            JsValue::Undefined => ValueType::Undefined,
            JsValue::Null => ValueType::Null,
            JsValue::Boolean(_) => ValueType::Boolean,
            JsValue::Number(_) => ValueType::Number,
            JsValue::String(_) => ValueType::String,
            JsValue::Symbol(_) => ValueType::Symbol,
            JsValue::BigInt(_) => ValueType::BigInt,
            JsValue::Object(_) => ValueType::Object,
            JsValue::Array(_) => ValueType::Array,
            JsValue::Function { .. } => ValueType::Function,
            JsValue::Promise => ValueType::Promise,
            JsValue::External(_) => ValueType::External,
        }
    }

    /// Check if the value is undefined
    pub fn is_undefined(&self) -> bool {
        matches!(self, JsValue::Undefined)
    }

    /// Check if the value is null
    pub fn is_null(&self) -> bool {
        matches!(self, JsValue::Null)
    }

    /// Check if the value is null or undefined
    pub fn is_null_or_undefined(&self) -> bool {
        self.is_null() || self.is_undefined()
    }

    /// Check if the value is a boolean
    pub fn is_boolean(&self) -> bool {
        matches!(self, JsValue::Boolean(_))
    }

    /// Check if the value is a number
    pub fn is_number(&self) -> bool {
        matches!(self, JsValue::Number(_))
    }

    /// Check if the value is a string
    pub fn is_string(&self) -> bool {
        matches!(self, JsValue::String(_))
    }

    /// Check if the value is an object
    pub fn is_object(&self) -> bool {
        matches!(self, JsValue::Object(_))
    }

    /// Check if the value is an array
    pub fn is_array(&self) -> bool {
        matches!(self, JsValue::Array(_))
    }

    /// Check if the value is a function
    pub fn is_function(&self) -> bool {
        matches!(self, JsValue::Function { .. })
    }

    /// Try to get the boolean value
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            JsValue::Boolean(b) => Some(*b),
            _ => None,
        }
    }

    /// Try to get the number value
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            JsValue::Number(n) => Some(*n),
            _ => None,
        }
    }

    /// Try to get the string value
    pub fn as_str(&self) -> Option<&str> {
        match self {
            JsValue::String(s) => Some(s.as_str()),
            _ => None,
        }
    }

    /// Try to get the object value
    pub fn as_object(&self) -> Option<&HashMap<String, JsValue>> {
        match self {
            JsValue::Object(o) => Some(o),
            _ => None,
        }
    }

    /// Try to get the array value
    pub fn as_array(&self) -> Option<&Vec<JsValue>> {
        match self {
            JsValue::Array(a) => Some(a),
            _ => None,
        }
    }

    /// Convert to a serde_json::Value
    pub fn to_json(&self) -> serde_json::Value {
        match self {
            JsValue::Undefined => serde_json::Value::Null,
            JsValue::Null => serde_json::Value::Null,
            JsValue::Boolean(b) => serde_json::Value::Bool(*b),
            JsValue::Number(n) => serde_json::Value::Number(
                serde_json::Number::from_f64(*n).unwrap_or(serde_json::Number::from(0)),
            ),
            JsValue::String(s) => serde_json::Value::String(s.clone()),
            JsValue::BigInt(i) => serde_json::Value::Number(serde_json::Number::from(*i)),
            JsValue::Object(o) => {
                let mut map = serde_json::Map::new();
                for (k, v) in o {
                    map.insert(k.clone(), v.to_json());
                }
                serde_json::Value::Object(map)
            }
            JsValue::Array(a) => serde_json::Value::Array(a.iter().map(|v| v.to_json()).collect()),
            _ => serde_json::Value::Null,
        }
    }

    /// Convert from a serde_json::Value
    pub fn from_json(value: &serde_json::Value) -> Self {
        match value {
            serde_json::Value::Null => JsValue::Null,
            serde_json::Value::Bool(b) => JsValue::Boolean(*b),
            serde_json::Value::Number(n) => {
                if let Some(i) = n.as_i64() {
                    JsValue::Number(i as f64)
                } else if let Some(f) = n.as_f64() {
                    JsValue::Number(f)
                } else {
                    JsValue::Number(0.0)
                }
            }
            serde_json::Value::String(s) => JsValue::String(s.clone()),
            serde_json::Value::Array(a) => {
                JsValue::Array(a.iter().map(|v| JsValue::from_json(v)).collect())
            }
            serde_json::Value::Object(o) => {
                let mut map = HashMap::new();
                for (k, v) in o {
                    map.insert(k.clone(), JsValue::from_json(v));
                }
                JsValue::Object(map)
            }
        }
    }
}

impl Default for JsValue {
    fn default() -> Self {
        JsValue::Undefined
    }
}

impl From<bool> for JsValue {
    fn from(value: bool) -> Self {
        JsValue::Boolean(value)
    }
}

impl From<f64> for JsValue {
    fn from(value: f64) -> Self {
        JsValue::Number(value)
    }
}

impl From<i32> for JsValue {
    fn from(value: i32) -> Self {
        JsValue::Number(value as f64)
    }
}

impl From<i64> for JsValue {
    fn from(value: i64) -> Self {
        JsValue::BigInt(value)
    }
}

impl From<String> for JsValue {
    fn from(value: String) -> Self {
        JsValue::String(value)
    }
}

impl From<&str> for JsValue {
    fn from(value: &str) -> Self {
        JsValue::String(value.to_string())
    }
}

impl From<HashMap<String, JsValue>> for JsValue {
    fn from(value: HashMap<String, JsValue>) -> Self {
        JsValue::Object(value)
    }
}

impl From<Vec<JsValue>> for JsValue {
    fn from(value: Vec<JsValue>) -> Self {
        JsValue::Array(value)
    }
}
