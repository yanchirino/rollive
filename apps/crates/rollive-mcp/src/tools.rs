use serde_json::Value;

use crate::ToolInfo;

/// The app's operations as the agent server publishes them.
pub trait Tools: Send + Sync + 'static {
    fn list(&self) -> Vec<ToolInfo>;

    /// Runs one tool; may block, so the server calls it off the async runtime.
    fn call(&self, name: &str, args: Value) -> Result<Value, String>;
}
