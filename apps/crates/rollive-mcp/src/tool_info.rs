use serde_json::{Map, Value};

/// What an agent sees of one tool: its name, what it does and the JSON schema of its arguments.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolInfo {
    pub name: &'static str,
    pub description: &'static str,
    pub input_schema: Map<String, Value>,
}
