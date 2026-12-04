//! The node offers a plugin's tools from `tracon-plugin.toml` without
//! starting it, when every `[[tool]]` declares its `description` and
//! `input_schema` (tracon #1301), and refuses a start whose `tools/list`
//! describes a tool otherwise. So each one declares exactly what `serve`
//! lists.

use serde_json::Value;

#[test]
fn each_tool_declares_the_description_and_schema_serve_lists() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tracon-plugin.toml"))
        .unwrap();
    // Read as the node reads it: TOML into JSON values.
    let manifest: Value = toml::from_str(&text).unwrap();
    let declared = manifest["tool"].as_array().unwrap();
    let listed: Vec<Value> = sql_review::mcp::plugin_definitions();
    assert_eq!(declared.len(), listed.len());
    for tool in &listed {
        let name = tool["name"].as_str().unwrap();
        let entry = declared
            .iter()
            .find(|t| t["name"] == name)
            .unwrap_or_else(|| panic!("{name} is not declared"));
        // The node compares descriptions trimmed, schemas exactly.
        assert_eq!(
            entry["description"].as_str().map(str::trim),
            tool["description"].as_str().map(str::trim),
            "{name}'s description"
        );
        assert_eq!(
            entry["input_schema"], tool["inputSchema"],
            "{name}'s input_schema"
        );
    }
}
