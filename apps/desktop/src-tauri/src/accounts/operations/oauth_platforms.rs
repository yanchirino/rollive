#[allow(unused_imports)]
use crate::catalog::{NoArgs, Operation, OperationError};
use rollive_auth::Provider;
use rollive_setup::Platform;
use tauri::AppHandle;

#[derive(Debug)]
pub struct OauthPlatforms;

impl Operation<AppHandle> for OauthPlatforms {
    const NAME: &'static str = "oauth_platforms";
    const DESCRIPTION: &'static str =
        "Platforms this build can sign in to; the others connect with a pasted stream key.";
    type Args = NoArgs;
    type Output = Vec<Platform>;

    fn run(_: &AppHandle, _: NoArgs) -> std::result::Result<Vec<Platform>, OperationError> {
        Ok(perform())
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform() -> Vec<Platform> {
    Platform::with_accounts()
        .into_iter()
        .filter(|p| Provider::of(*p).is_some_and(|provider| provider.client_id.is_some()))
        .collect()
}
