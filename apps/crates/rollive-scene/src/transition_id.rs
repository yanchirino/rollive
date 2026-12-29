crate::uuid_id!(TransitionId);

impl TransitionId {
    /// Reserved for a quick cut that does not belong to the named transition list.
    pub const INSTANT_CUT: Self = Self(::uuid::Uuid::from_u128(0));
}
