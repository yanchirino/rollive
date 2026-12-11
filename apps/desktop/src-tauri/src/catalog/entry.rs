use schemars::{JsonSchema, Schema};
use serde_json::Value;

use super::{Operation, OperationError};

/// An operation with its types erased, so the registry can list them side by side.
#[derive(Debug)]
pub struct Entry<C> {
    pub name: &'static str,
    pub description: &'static str,
    pub remote: bool,
    pub args_schema: fn() -> Schema,
    pub call: fn(&C, Value) -> Result<Value, OperationError>,
    #[cfg(feature = "ts")]
    pub binding: fn() -> super::Binding,
}

impl<C> Entry<C> {
    pub const fn of<O: Operation<C>>() -> Self {
        Self {
            name: O::NAME,
            description: O::DESCRIPTION,
            remote: O::REMOTE,
            args_schema: schema::<O::Args>,
            call: call::<C, O>,
            #[cfg(feature = "ts")]
            binding: super::Binding::of::<O::Args, O::Output>,
        }
    }
}

fn schema<A: JsonSchema>() -> Schema {
    schemars::schema_for!(A)
}

fn call<C, O: Operation<C>>(context: &C, args: Value) -> Result<Value, OperationError> {
    let args = serde_json::from_value(args).map_err(OperationError::InvalidArgs)?;
    let output = O::run(context, args).inspect_err(|error| {
        tracing::warn!(operation = O::NAME, %error, "operation failed");
    })?;
    serde_json::to_value(output).map_err(OperationError::Output)
}
