pub mod validator;

pub fn validate_json(_schema_json: &str, _instance_json: &str) -> String {
    String::from(
        r#"{"valid":false,"error":{"path":"$","message":"validator not implemented yet"}}"#,
    )
}
