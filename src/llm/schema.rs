//! Checking a reply against the JSON schema its request sent
//! (REQ-LLM-5). Only the parts thwarter's requests use: `type`,
//! `properties`, `required`, `items`, `enum`, `minLength` and
//! `maxLength`. Anything else in a schema is ignored, so a schema may say
//! more than this checks, never less.

use serde_json::Value;

/// Whether `value` meets `schema`.
pub fn conforms(value: &Value, schema: &Value) -> bool {
    let Some(schema) = schema.as_object() else { return true };
    if let Some(kind) = schema.get("type").and_then(Value::as_str) {
        let fits = match kind {
            "object" => value.is_object(),
            "array" => value.is_array(),
            "string" => value.is_string(),
            "integer" => value.is_i64() || value.is_u64(),
            "number" => value.is_number(),
            "boolean" => value.is_boolean(),
            "null" => value.is_null(),
            _ => true,
        };
        if !fits {
            return false;
        }
    }
    if let Some(options) = schema.get("enum").and_then(Value::as_array) {
        if !options.contains(value) {
            return false;
        }
    }
    if let Some(text) = value.as_str() {
        let n = text.chars().count() as u64;
        if schema.get("minLength").and_then(Value::as_u64).is_some_and(|min| n < min) {
            return false;
        }
        if schema.get("maxLength").and_then(Value::as_u64).is_some_and(|max| n > max) {
            return false;
        }
    }
    if let Some(map) = value.as_object() {
        let required = schema.get("required").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str);
        for key in required {
            if !map.contains_key(key) {
                return false;
            }
        }
        if let Some(props) = schema.get("properties").and_then(Value::as_object) {
            for (key, sub) in props {
                if map.get(key).is_some_and(|v| !conforms(v, sub)) {
                    return false;
                }
            }
        }
    }
    if let (Some(items), Some(list)) = (schema.get("items"), value.as_array()) {
        if !list.iter().all(|v| conforms(v, items)) {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn replies_are_checked_against_their_schema() {
        let schema = json!({
            "type": "object",
            "required": ["choice", "lines"],
            "properties": {
                "choice": { "type": "string", "enum": ["flee", "fight"] },
                "lines": { "type": "array", "items": { "type": "string", "minLength": 1 } },
                "mood": { "type": "integer" }
            }
        });
        assert!(conforms(&json!({ "choice": "flee", "lines": ["Run!"] }), &schema));
        assert!(conforms(&json!({ "choice": "fight", "lines": [], "extra": true }), &schema));
        assert!(!conforms(&json!({ "choice": "dance", "lines": [] }), &schema));
        assert!(!conforms(&json!({ "choice": "flee" }), &schema));
        assert!(!conforms(&json!({ "choice": "flee", "lines": [""] }), &schema));
        assert!(!conforms(&json!({ "choice": "flee", "lines": [], "mood": 1.5 }), &schema));
        assert!(!conforms(&json!(["flee"]), &schema));
    }
}
