use schemars::JsonSchema;
use serde::Serialize;
use serde::de::DeserializeOwned;

use super::{Bindable, OperationError};

/// One thing the app can do, defined once for the webview, the agent server and the remote.
pub trait Operation<C> {
    const NAME: &'static str;
    const DESCRIPTION: &'static str;
    const REMOTE: bool = false;
    type Args: DeserializeOwned + JsonSchema + Bindable;
    type Output: Serialize + Bindable;

    fn run(context: &C, args: Self::Args) -> Result<Self::Output, OperationError>;
}
