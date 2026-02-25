pub mod validator;

use serde_json::Value;
use validator::{ValidationError, ValidationResult, validate};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn validate_json(schema_json: &str, instance_json: &str) -> String {
    let schema = match serde_json::from_str::<Value>(schema_json) {
        Ok(value) => value,
        Err(err) => return serialize_error("schema", format!("invalid JSON: {}", err)),
    };

    let instance = match serde_json::from_str::<Value>(instance_json) {
        Ok(value) => value,
        Err(err) => return serialize_error("instance", format!("invalid JSON: {}", err)),
    };

    let result = validate(&schema, &instance);
    serde_json::to_string(&result).unwrap_or_else(|_| {
        String::from(
            r#"{"valid":false,"error":{"path":"$","message":"failed to serialize result"}}"#,
        )
    })
}

fn serialize_error(path: &str, message: String) -> String {
    let result = ValidationResult {
        valid: false,
        error: Some(ValidationError {
            path: path.to_string(),
            message,
        }),
    };

    serde_json::to_string(&result).unwrap_or_else(|_| {
        String::from(
            r#"{"valid":false,"error":{"path":"$","message":"failed to serialize result"}}"#,
        )
    })
}
