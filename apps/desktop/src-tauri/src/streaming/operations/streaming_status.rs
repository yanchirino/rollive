use super::super::handle::StreamingHandle;
use super::super::status::StreamingStatus;
use crate::catalog::{NoArgs, Operation, OperationError};
#[allow(unused_imports)]
use crate::streaming::support::*;
use tauri::{AppHandle, Manager};

#[derive(Debug)]
pub struct GetStreamingStatus;

impl Operation<AppHandle> for GetStreamingStatus {
    const NAME: &'static str = "streaming_status";
    const DESCRIPTION: &'static str =
        "Whether the stream is live and the state of each destination.";
    type Args = NoArgs;
    type Output = StreamingStatus;

    fn run(app: &AppHandle, _: NoArgs) -> std::result::Result<StreamingStatus, OperationError> {
        Ok(perform(app.clone()))
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle) -> StreamingStatus {
    let streaming = app.state::<StreamingHandle>();
    streaming.status()
}
