use crate::provider::adapter::ModelCompletionRequest;
use serde_json::{Value, json};

fn strip_meta_schema(schema: &Value) -> Value {
    const META_KEYS: [&str; 9] = [
        "$schema",
        "$id",
        "$anchor",
        "$dynamicAnchor",
        "$vocabulary",
        "$comment",
        "$defs",
        "definitions",
        "additionalProperties",
    ];
    match schema {
        Value::Array(items) => Value::Array(items.iter().map(strip_meta_schema).collect()),
        Value::Object(map) => Value::Object(
            map.iter()
                .filter(|(k, _)| !META_KEYS.contains(&k.as_str()))
                .map(|(k, v)| (k.clone(), strip_meta_schema(v)))
                .collect(),
        ),
        other => other.clone(),
    }
}

fn ensure_root_object(schema: &Value) -> Value {
    match schema {
        Value::Object(map) if map.contains_key("type") => schema.clone(),
        Value::Object(map) => {
            let mut out = map.clone();
            out.insert("type".to_string(), json!("object"));
            out.entry("properties").or_insert_with(|| json!({}));
            Value::Object(out)
        }
        _ => json!({ "type": "object", "properties": {} }),
    }
}

pub(super) fn convert_tools(request: &ModelCompletionRequest) -> Option<Value> {
    if request.tools.is_empty() {
        return None;
    }
    let mut tools: Vec<_> = request.tools.iter().collect();
    tools.sort_by(|a, b| a.name.cmp(&b.name));
    let declarations: Vec<Value> = tools
        .into_iter()
        .map(|tool| {
            let schema = strip_meta_schema(&tool.parameters);
            let schema = ensure_root_object(&schema);
            json!({
                "name": tool.name,
                "description": tool.description,
                "parametersJsonSchema": schema,
            })
        })
        .collect();
    Some(json!([{ "functionDeclarations": declarations }]))
}
