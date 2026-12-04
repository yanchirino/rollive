/// Window labels of projectors start with this, followed by a unique number.
pub const PROJECTOR_LABEL_PREFIX: &str = "projector-";

pub fn is_projector(label: &str) -> bool {
    label.starts_with(PROJECTOR_LABEL_PREFIX)
}
