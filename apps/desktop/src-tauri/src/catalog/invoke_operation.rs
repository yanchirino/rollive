#![allow(
    clippy::needless_pass_by_value,
    reason = "Tauri deserializes command arguments by value"
)]

use serde_json::Value;
use tauri::AppHandle;

use super::{OPERATIONS, OperationError, dispatch_blocking};

#[tauri::command]
pub async fn invoke_operation(
    app: AppHandle,
    name: String,
    args: Value,
) -> Result<Value, OperationError> {
    dispatch_blocking(OPERATIONS, app, name, args).await
}
