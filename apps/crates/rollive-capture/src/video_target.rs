use rollive_scene::CameraFormat;

use crate::screen_options::ScreenOptions;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum VideoTarget {
    /// The display with this UUID (or numeric id saved earlier); empty means the main display.
    Display {
        id: String,
        options: ScreenOptions,
    },
    Window {
        id: String,
        options: ScreenOptions,
    },
    /// Every window of the application with `bundle_id`, on the display `display`.
    Application {
        display: String,
        bundle_id: String,
        options: ScreenOptions,
    },
    Camera {
        id: String,
        format: CameraFormat,
        buffering: bool,
    },
}
