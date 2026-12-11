use serde::{Deserialize, Serialize};

use crate::browser_settings::BrowserSettings;
use crate::camera_format::CameraFormat;
use crate::chat_overlay_settings::ChatOverlaySettings;
use crate::clamp_to::clamp_to;
use crate::extension_config::ExtensionConfig;
use crate::featured_settings::FeaturedSettings;
use crate::image_settings::ImageSettings;
use crate::media_settings::MediaSettings;
use crate::scene_id::SceneId;
use crate::slideshow_settings::SlideshowSettings;
use crate::text_settings::TextSettings;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum SourceKind {
    /// `width`×`height` within `COLOR_SIZE_RANGE`.
    Color {
        rgba: u32,
        width: u32,
        height: u32,
    },
    Image(ImageSettings),
    Text(TextSettings),
    /// `display_id` is the display's UUID; numeric ids saved earlier resolve when opening.
    Display {
        display_id: String,
        #[serde(default = "enabled")]
        show_cursor: bool,
        #[serde(default = "enabled")]
        hide_rollive: bool,
    },
    Window {
        window_id: String,
        #[serde(default = "enabled")]
        show_cursor: bool,
        #[serde(default)]
        show_hidden: bool,
        #[serde(default)]
        show_empty_names: bool,
    },
    /// Every window of one application on one display.
    Application {
        display_id: String,
        bundle_id: String,
        #[serde(default = "enabled")]
        show_cursor: bool,
        #[serde(default)]
        show_hidden: bool,
    },
    Game {
        window_id: String,
    },
    Camera {
        device_id: String,
        #[serde(default)]
        format: CameraFormat,
        /// Frames wait in a small queue for smooth timing; off delivers each frame at once.
        #[serde(default = "enabled")]
        buffering: bool,
    },
    /// `device_id` is `"default"` to follow the system's default input.
    AudioInput {
        device_id: String,
        #[serde(default = "enabled")]
        downmix: bool,
        #[serde(default)]
        channel_map: Vec<i32>,
    },
    /// What the system plays, or one application by bundle id; names saved earlier still match.
    AudioOutput {
        app: Option<String>,
    },
    /// What one output device plays.
    AudioDeviceOutput {
        device_id: String,
        #[serde(default = "enabled")]
        downmix: bool,
        #[serde(default)]
        channel_map: Vec<i32>,
    },
    Media(MediaSettings),
    Slideshow(SlideshowSettings),
    Browser(BrowserSettings),
    /// The audience's live chat, drawn by an internal page.
    Chat(ChatOverlaySettings),
    /// The chat message currently featured, drawn by an internal page.
    FeaturedMessage(FeaturedSettings),
    Scene {
        scene: SceneId,
    },
    /// `width`×`height` is the extent of the group's items, kept up to date as it changes.
    Group {
        scene: SceneId,
        width: u32,
        height: u32,
    },
    /// The guest admitted into this 1-based slot, whoever it is.
    RemoteGuest {
        slot: u8,
        /// The source takes the guest's name until it is renamed by hand.
        #[serde(default = "enabled")]
        follows_guest: bool,
    },
    /// Frames drawn by an installed extension at the size and rate its manifest declares.
    Extension(ExtensionConfig),
}

/// Allowed width and height of a colour source.
const COLOR_SIZE_RANGE: std::ops::RangeInclusive<u32> = 1..=4096;
const DEFAULT_COLOR: u32 = 0xd1d1_d1ff;
const DEFAULT_COLOR_SIZE: (u32, u32) = (1920, 1080);

impl SourceKind {
    /// A new colour source: opaque light grey at 1920×1080.
    pub fn color() -> Self {
        Self::Color {
            rgba: DEFAULT_COLOR,
            width: DEFAULT_COLOR_SIZE.0,
            height: DEFAULT_COLOR_SIZE.1,
        }
    }

    /// The scene this source shows, for nested scenes and groups.
    pub fn nested_scene(&self) -> Option<SceneId> {
        match self {
            Self::Scene { scene } | Self::Group { scene, .. } => Some(*scene),
            _ => None,
        }
    }

    /// Sources that deliver frames on their own clock, the ones deinterlacing applies to.
    pub fn is_async_video(&self) -> bool {
        matches!(
            self,
            Self::Camera { .. } | Self::Media(_) | Self::RemoteGuest { .. }
        )
    }

    pub fn has_video(&self) -> bool {
        !matches!(
            self,
            Self::AudioInput { .. } | Self::AudioOutput { .. } | Self::AudioDeviceOutput { .. }
        )
    }

    /// Whether studio mode may give the program its own copy. Devices, captures, audio and guests
    /// are never copied: opening them twice would fight over the same hardware or connection.
    /// Media keeps one playback clock for every scene that shows it.
    pub fn is_duplicable(&self) -> bool {
        matches!(
            self,
            Self::Color { .. } | Self::Image(_) | Self::Text(_) | Self::Slideshow(_)
        )
    }

    /// The same source with every setting brought inside its allowed range.
    #[must_use]
    pub fn sanitized(self) -> Self {
        match self {
            Self::Media(media) => Self::Media(media.sanitized()),
            Self::Slideshow(slideshow) => Self::Slideshow(slideshow.sanitized()),
            Self::Browser(browser) => Self::Browser(browser.sanitized()),
            Self::Text(text) => Self::Text(text.sanitized()),
            Self::Chat(chat) => Self::Chat(chat.sanitized()),
            Self::FeaturedMessage(featured) => Self::FeaturedMessage(featured.sanitized()),
            Self::Color {
                rgba,
                width,
                height,
            } => Self::Color {
                rgba,
                width: clamp_to(width, &COLOR_SIZE_RANGE),
                height: clamp_to(height, &COLOR_SIZE_RANGE),
            },
            other => other,
        }
    }
}

fn enabled() -> bool {
    true
}
