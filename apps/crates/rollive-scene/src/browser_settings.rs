use serde::{Deserialize, Serialize};

use crate::browser_input::BrowserInput;
use crate::clamp_to::clamp_to;
use crate::page_permission::PagePermission;

/// A web page rendered off screen with a transparent background at `width`×`height`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "independent switches of the source's settings form"
)]
pub struct BrowserSettings {
    pub input: BrowserInput,
    /// Within `BROWSER_SIZE_RANGE`.
    pub width: u32,
    pub height: u32,
    /// Within `BROWSER_FPS_RANGE`; used only with `custom_fps`.
    pub fps: u32,
    /// Renders at `fps` instead of the canvas frame rate.
    pub custom_fps: bool,
    /// Injected into every page it loads.
    pub css: String,
    /// Closes the page while no view shows it and loads it again when shown.
    pub shutdown_when_hidden: bool,
    /// Reloads the page each time it becomes active.
    pub refresh_when_active: bool,
    /// Sends the page's sound through the mixer; without it the page is silent.
    pub reroute_audio: bool,
    pub page_permissions: PagePermission,
}

pub const BROWSER_SIZE_RANGE: std::ops::RangeInclusive<u32> = 1..=8192;
pub const BROWSER_FPS_RANGE: std::ops::RangeInclusive<u32> = 1..=60;
const DEFAULT_BROWSER_CSS: &str =
    "body { background-color: rgba(0, 0, 0, 0); margin: 0px auto; overflow: hidden; }";

impl BrowserSettings {
    pub fn url(url: &str) -> Self {
        Self {
            input: BrowserInput::Url { url: url.into() },
            ..Self::default()
        }
    }

    /// The rate the page paints at on a canvas running at `canvas_fps`.
    pub fn render_fps(&self, canvas_fps: f64) -> u32 {
        if self.custom_fps {
            return self.fps;
        }
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "clamped to the fps range before the cast"
        )]
        let canvas = canvas_fps.round().clamp(
            f64::from(*BROWSER_FPS_RANGE.start()),
            f64::from(*BROWSER_FPS_RANGE.end()),
        ) as u32;
        canvas
    }

    pub(crate) fn sanitized(self) -> Self {
        Self {
            width: clamp_to(self.width, &BROWSER_SIZE_RANGE),
            height: clamp_to(self.height, &BROWSER_SIZE_RANGE),
            fps: clamp_to(self.fps, &BROWSER_FPS_RANGE),
            ..self
        }
    }
}

impl Default for BrowserSettings {
    fn default() -> Self {
        Self {
            input: BrowserInput::default(),
            width: 800,
            height: 600,
            fps: 30,
            custom_fps: false,
            css: DEFAULT_BROWSER_CSS.into(),
            shutdown_when_hidden: false,
            refresh_when_active: false,
            reroute_audio: false,
            page_permissions: PagePermission::default(),
        }
    }
}
