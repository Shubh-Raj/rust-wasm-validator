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

    if schema_type == "number"
        && let Some(min_value) = schema
            .get("min")
            .or_else(|| schema.get("minimum"))
            .and_then(Value::as_f64)
        && let Some(number) = instance.as_f64()
        && number < min_value
    {
        return Some(ValidationError {
            path: normalize_path(path),
            message: format!("value must be >= {}", format_number(min_value)),
        });
    }

    if schema_type == "object"
        && let Some(object) = instance.as_object()
    {
        if let Some(required_fields) = schema.get("required").and_then(Value::as_array) {
            for field in required_fields {
                if let Some(field_name) = field.as_str()
                    && !object.contains_key(field_name)
                {
                    return Some(ValidationError {
                        path: join_path(path, field_name),
                        message: "is required".to_string(),
                    });
                }
            }
        }

        if let Some(properties) = schema.get("properties").and_then(Value::as_object) {
            for (field_name, field_schema) in properties {
                if let Some(field_value) = object.get(field_name) {
                    let child_path = join_path(path, field_name);
                    if let Some(error) = validate_node(field_schema, field_value, &child_path) {
                        return Some(error);
                    }
                }
            }
        }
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

fn join_path(parent: &str, child: &str) -> String {
    if parent.is_empty() {
        child.to_string()
    } else {
        format!("{}.{}", parent, child)
    }
}

fn format_number(value: f64) -> String {
    if value.fract() == 0.0 {
        format!("{value:.0}")
    } else {
        value.to_string()
    }
}
