use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::guest_state::GuestState;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Guest {
    pub id: Uuid,
    pub name: String,
    /// Browser and OS as the guest page reports them.
    pub agent: String,
    pub audio_only: bool,
    pub state: GuestState,
    /// 1-based slot the guest fills once admitted.
    pub slot: Option<u8>,
}
