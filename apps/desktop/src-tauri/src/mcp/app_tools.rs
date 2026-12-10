use rollive_mcp::{ToolInfo, Tools};
use serde_json::Value;
use tauri::AppHandle;

use crate::catalog::{OPERATIONS, dispatch};

/// The operation catalog as agent tools.
#[derive(Debug)]
pub struct AppTools {
    pub app: AppHandle,
}

impl Tools for AppTools {
    fn list(&self) -> Vec<ToolInfo> {
        OPERATIONS
            .iter()
            .map(|op| ToolInfo {
                name: op.name,
                description: op.description,
                input_schema: (op.args_schema)().as_object().cloned().unwrap_or_default(),
            })
            .collect()
    }

    fn call(&self, name: &str, args: Value) -> Result<Value, String> {
        dispatch(OPERATIONS, &self.app, name, args).map_err(|error| error.to_string())
    }
}
