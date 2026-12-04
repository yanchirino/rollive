/// Why a module is not a usable extension.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ManifestError {
    #[error("unsupported ABI version {0}")]
    UnsupportedAbi(u32),
    #[error("invalid id {0:?}")]
    InvalidId(String),
    #[error("empty name or version")]
    MissingText,
    #[error("source size or rate out of range")]
    InvalidSource,
    #[error("property {0:?} is repeated or has an invalid range or default")]
    InvalidProperty(String),
    #[error("manifest is not valid JSON: {0}")]
    Malformed(String),
}
