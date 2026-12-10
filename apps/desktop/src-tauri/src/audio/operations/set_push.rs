use super::super::push::Push;
use super::super::talk_handle::TalkHandle;
#[allow(unused_imports)]
use crate::catalog::{Operation, OperationError};
use rollive_scene::SourceId;
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct SetPushArgs {
    pub push: Push,
    pub source: Option<SourceId>,
    pub held: bool,
}

#[derive(Debug)]
pub struct SetPush;

impl Operation<AppHandle> for SetPush {
    const NAME: &'static str = "set_push";
    const DESCRIPTION: &'static str =
        "Holds or releases push-to-talk or push-to-mute for a microphone.";
    type Args = SetPushArgs;
    type Output = ();

    fn run(app: &AppHandle, args: SetPushArgs) -> std::result::Result<(), OperationError> {
        perform(app.clone(), args.push, args.source, args.held);
        Ok(())
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(app: AppHandle, push: Push, source: Option<SourceId>, held: bool) {
    let talk = app.state::<TalkHandle>();
    talk.set(push, source, held);
}
