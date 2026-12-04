use serde_json::Value;

use crate::error::{Result, SetupError};
use crate::migrations::migrate;
use crate::setup::{CURRENT_VERSION, Setup};

pub fn decode(bytes: &[u8]) -> Result<Setup> {
    let mut value: Value = serde_json::from_slice(bytes)?;
    let version = value
        .get("version")
        .and_then(Value::as_u64)
        .ok_or(SetupError::MissingVersion)?;
    if version > u64::from(CURRENT_VERSION) {
        return Err(SetupError::NewerVersion(version));
    }
    migrate(
        &mut value,
        u32::try_from(version).unwrap_or(CURRENT_VERSION),
    );
    let mut setup: Setup = serde_json::from_value(value)?;
    setup.scenes.drop_cycles();
    setup.transitions = setup.transitions.normalized();
    setup.prune();
    Ok(setup)
}

pub fn encode(setup: &Setup) -> Result<Vec<u8>> {
    Ok(serde_json::to_vec_pretty(setup)?)
}
