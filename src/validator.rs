use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValidationError {
    pub path: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValidationResult {
    pub valid: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<ValidationError>,
}

pub fn validate(schema: &Value, instance: &Value) -> ValidationResult {
    match validate_node(schema, instance, "") {
        Some(error) => ValidationResult {
            valid: false,
            error: Some(error),
        },
        None => ValidationResult {
            valid: true,
            error: None,
        },
    }
}

fn validate_node(schema: &Value, instance: &Value, path: &str) -> Option<ValidationError> {
    let schema_type = schema.get("type").and_then(Value::as_str)?;

    let type_ok = match schema_type {
        "string" => instance.is_string(),
        "number" => instance.is_number(),
        "object" => instance.is_object(),
        _ => {
            return Some(ValidationError {
                path: normalize_path(path),
                message: format!("unsupported schema type '{}'", schema_type),
            });
        }
    };

    if !type_ok {
        return Some(ValidationError {
            path: normalize_path(path),
            message: format!("expected type {}", schema_type),
        });
    }

    None
}

fn normalize_path(path: &str) -> String {
    if path.is_empty() {
        "$".to_string()
    } else {
        path.to_string()
    }
}
