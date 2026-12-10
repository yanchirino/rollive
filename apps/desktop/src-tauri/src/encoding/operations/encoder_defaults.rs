use crate::catalog::{Operation, OperationError};
use rollive_setup::{EncoderId, VideoEncoderSettings};
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::AppHandle;

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct EncoderDefaultsArgs {
    pub id: EncoderId,
}

#[derive(Debug)]
pub struct EncoderDefaults;

impl Operation<AppHandle> for EncoderDefaults {
    const NAME: &'static str = "encoder_defaults";
    const DESCRIPTION: &'static str =
        "Fresh settings for `id`, for when the user switches encoder.";
    type Args = EncoderDefaultsArgs;
    type Output = VideoEncoderSettings;

    fn run(
        _: &AppHandle,
        args: EncoderDefaultsArgs,
    ) -> std::result::Result<VideoEncoderSettings, OperationError> {
        Ok(perform(args.id))
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(id: EncoderId) -> VideoEncoderSettings {
    id.defaults()
}
