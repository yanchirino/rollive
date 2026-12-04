/// Who an OAuth token belongs to and what it streams with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub name: String,
    pub channel: String,
    pub key: String,
}
