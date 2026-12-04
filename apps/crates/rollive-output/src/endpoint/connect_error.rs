/// Why a destination did not open: `Permanent` failures can never succeed by retrying.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ConnectError {
    Permanent,
    Transient,
}
