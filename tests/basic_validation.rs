use rust_wasm_validator::validate_json;
use serde_json::Value;

fn run(schema: &str, instance: &str) -> Value {
    let result_json = validate_json(schema, instance);
    serde_json::from_str(&result_json).expect("validator should return valid JSON")
}

#[test]
fn valid_object_passes_validation() {
    let schema = r#"
    {
        "type": "object",
        "required": ["name", "age"],
        "properties": {
            "name": { "type": "string" },
            "age": { "type": "number", "min": 18 }
        }
    }
    "#;

    let instance = r#"{ "name": "Alice", "age": 21 }"#;
    let result = run(schema, instance);

    assert_eq!(result["valid"], true);
    assert!(result.get("error").is_none());
}

#[test]
fn missing_required_field_fails_validation() {
    let schema = r#"
    {
        "type": "object",
        "required": ["name", "age"],
        "properties": {
            "name": { "type": "string" },
            "age": { "type": "number" }
        }
    }
    "#;

    let instance = r#"{ "name": "Alice" }"#;
    let result = run(schema, instance);

    assert_eq!(result["valid"], false);
    assert_eq!(result["error"]["path"], "age");
    assert_eq!(result["error"]["message"], "is required");
}

#[test]
fn type_mismatch_fails_validation() {
    let schema = r#"
    {
        "type": "object",
        "properties": {
            "age": { "type": "number" }
        }
    }
    "#;

    let instance = r#"{ "age": "fifteen" }"#;
    let result = run(schema, instance);

    assert_eq!(result["valid"], false);
    assert_eq!(result["error"]["path"], "age");
    assert_eq!(result["error"]["message"], "expected type number");
}

#[test]
fn nested_errors_include_full_path() {
    let schema = r#"
    {
        "type": "object",
        "required": ["user"],
        "properties": {
            "user": {
                "type": "object",
                "required": ["address"],
                "properties": {
                    "address": {
                        "type": "object",
                        "required": ["zip"],
                        "properties": {
                            "zip": { "type": "number" }
                        }
                    }
                }
            }
        }
    }
    "#;

    let instance = r#"{ "user": { "address": {} } }"#;
    let result = run(schema, instance);

    assert_eq!(result["valid"], false);
    assert_eq!(result["error"]["path"], "user.address.zip");
    assert_eq!(result["error"]["message"], "is required");
}

#[test]
fn min_constraint_fails_with_expected_message() {
    let schema = r#"
    {
        "type": "object",
        "required": ["age"],
        "properties": {
            "age": { "type": "number", "min": 18 }
        }
    }
    "#;

    let instance = r#"{ "age": 15 }"#;
    let result = run(schema, instance);

    assert_eq!(result["valid"], false);
    assert_eq!(result["error"]["path"], "age");
    assert_eq!(result["error"]["message"], "value must be >= 18");
}
