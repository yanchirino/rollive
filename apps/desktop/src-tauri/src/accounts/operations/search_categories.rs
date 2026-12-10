use super::super::platform_api::with_api;
#[allow(unused_imports)]
use crate::catalog::{Operation, OperationError};
use rollive_setup::{Platform, PlatformCategory};
use schemars::JsonSchema;
use serde::Deserialize;
use tauri::AppHandle;

#[derive(Debug, Deserialize, JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct SearchCategoriesArgs {
    pub platform: Platform,
    pub query: String,
}

#[derive(Debug)]
pub struct SearchCategories;

impl Operation<AppHandle> for SearchCategories {
    const NAME: &'static str = "search_categories";
    const DESCRIPTION: &'static str =
        "Searches a platform's categories or games for the broadcast.";
    type Args = SearchCategoriesArgs;
    type Output = Vec<PlatformCategory>;

    fn run(
        _: &AppHandle,
        args: SearchCategoriesArgs,
    ) -> std::result::Result<Vec<PlatformCategory>, OperationError> {
        perform(args.platform, args.query).map_err(OperationError::failed)
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "arguments arrive deserialized and owned"
)]
fn perform(platform: Platform, query: String) -> Result<Vec<PlatformCategory>, String> {
    with_api(platform, |api| api.categories(&query)).map_err(|e| e.to_string())
}
