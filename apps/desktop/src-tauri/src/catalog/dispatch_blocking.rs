use serde_json::Value;

use super::entry::Entry;
use super::operation_error::OperationError;
use super::registry::dispatch;

/// Runs the operation on a blocking thread: operations may `block_on` async work, which panics
/// on an async runtime worker.
pub async fn dispatch_blocking<C: Send + 'static>(
    entries: &'static [Entry<C>],
    context: C,
    name: String,
    args: Value,
) -> Result<Value, OperationError> {
    tauri::async_runtime::spawn_blocking(move || dispatch(entries, &context, &name, args))
        .await
        .map_err(OperationError::failed)?
}
