use serde::Serialize;

/// A newer stable release than the running one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub version: String,
    pub current_version: String,
    /// Release notes, one change per line.
    pub notes: Vec<String>,
}

const BULLETS: &[char] = &['-', '*', '•'];

impl UpdateInfo {
    /// `body` is the release text; list markers and blank lines are dropped.
    pub fn new(version: &str, current_version: &str, body: Option<&str>) -> Self {
        let notes = body
            .unwrap_or_default()
            .lines()
            .map(|line| line.trim().trim_start_matches(BULLETS).trim().to_string())
            .filter(|line| !line.is_empty())
            .collect();
        Self {
            version: version.into(),
            current_version: current_version.into(),
            notes,
        }
    }
}
