use serde::{Deserialize, Serialize};

use crate::accessibility::Accessibility;
use crate::destination::Destination;
use crate::featured_prefs::FeaturedPrefs;
use crate::locale::Locale;
use crate::log_level::LogLevel;
use crate::multiview::MultiviewPrefs;
use crate::push_to_talk::PushToTalk;
use crate::remote_settings::RemoteSettings;
use crate::studio_prefs::StudioPrefs;
use crate::update_prefs::UpdatePrefs;

/// App-wide preferences that never change when switching setups.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct AppPrefs {
    pub locale: Locale,
    pub accessibility: Accessibility,
    pub active_setup: Option<String>,
    /// Hostname of a named Cloudflare tunnel; empty uses a quick tunnel.
    pub guest_domain: String,
    /// Studio mode as it was last left, restored when the app opens.
    #[serde(alias = "studioModeDefault")]
    pub studio_mode: bool,
    pub log_level: LogLevel,
    pub remote: RemoteSettings,
    /// Lets local AI agents drive the app; off until the user turns it on.
    pub mcp_enabled: bool,
    /// Output device for monitored sources; empty uses the system default.
    pub monitor_device: String,
    pub studio: StudioPrefs,
    pub multiview: MultiviewPrefs,
    /// Manifest ids of installed extensions the user switched off.
    pub disabled_extensions: Vec<String>,
    pub updates: UpdatePrefs,
    pub featured: FeaturedPrefs,
    /// Streaming destinations every setup can pick from.
    pub destinations: Vec<Destination>,
    /// Read once to move an older app-wide push-to-talk onto each microphone.
    #[serde(rename = "pushToTalk", skip_serializing)]
    #[cfg_attr(feature = "ts", ts(skip))]
    pub legacy_push_to_talk: Option<PushToTalk>,
}
