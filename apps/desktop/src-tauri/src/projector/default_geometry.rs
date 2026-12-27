use rollive_setup::{ProjectorKind, Setup, WindowGeometry};

use super::projector_layout::is_vertical;

pub const DEFAULT_GEOMETRY: WindowGeometry = WindowGeometry {
    x: 80,
    y: 80,
    width: 960,
    height: 540,
};

/// Short enough to fit a laptop display.
const UPRIGHT_GEOMETRY: WindowGeometry = WindowGeometry {
    x: 80,
    y: 80,
    width: 405,
    height: 720,
};

/// Where a projector of `kind` opens in a window when nothing says otherwise: upright for the
/// scenes of the vertical canvas.
pub fn default_geometry(setup: Option<&Setup>, kind: ProjectorKind) -> WindowGeometry {
    match (setup, kind) {
        (Some(setup), ProjectorKind::Scene { scene }) if is_vertical(setup, scene) => {
            UPRIGHT_GEOMETRY
        }
        _ => DEFAULT_GEOMETRY,
    }
}
