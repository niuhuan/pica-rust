//! 示例配置中的每个字段都应在配置文档中出现。

use serde_json::Value;

fn leaves(value: &Value, path: String, out: &mut Vec<String>) {
    match value {
        Value::Object(map) => {
            for (key, child) in map {
                let next = if path.is_empty() {
                    key.clone()
                } else {
                    format!("{path}.{key}")
                };
                leaves(child, next, out);
            }
        }
        Value::Array(items) => {
            for item in items {
                leaves(item, format!("{path}[]"), out);
            }
        }
        _ => out.push(path),
    }
}

#[test]
fn every_sample_field_is_documented() {
    let sample: Value =
        serde_json::from_str(include_str!("../examples/config.2.6.79.json")).unwrap();
    let docs = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/docs/configuration.md"
    ))
    .expect("docs/configuration.md");
    let mut paths = Vec::new();
    leaves(&sample, String::new(), &mut paths);
    paths.push("app.nonce".into());
    paths.push("app.app_uuid".into());
    paths.sort();
    paths.dedup();
    let missing: Vec<_> = paths
        .iter()
        .filter(|path| !docs.contains(&format!("`{path}`")))
        .collect();
    assert!(missing.is_empty(), "undocumented fields: {missing:?}");
}
