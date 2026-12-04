use rollive_render::{
    Canvas, Composition, Draw, ItemFades, Nested, compose, compose_moved, nested_layers,
};
use rollive_scene::{SceneCollection, SceneId, SourceId, Transform};
use rollive_setup::{FrameRate, Setup};

use super::focus::Focus;
use super::layout::PreviewLayout;
use super::switch_step::SwitchStep;

/// Everything the GPU needs for one frame, derived without touching the GPU.
#[derive(Debug, Clone, PartialEq)]
pub struct FramePlan {
    pub base: (u32, u32),
    pub rate: FrameRate,
    /// Scene and group textures the canvases show, each after the ones it shows itself.
    pub nested: Vec<(Nested, Vec<Draw>)>,
    pub canvases: Vec<(Canvas, Vec<Draw>)>,
    /// Scene and source canvases with the size each is shown at, no larger than the base.
    pub sizes: Vec<(Canvas, (u32, u32))>,
}

/// Composes the canvases the windows show, plus the program while recording. During `switch`
/// the leaving and the incoming pictures get canvases of their own for the transition to blend,
/// unless a stinger shows one at a time or a move draws its items on the program; `fades` plays
/// each item's show and hide.
pub fn plan(
    setup: &Setup,
    layout: &PreviewLayout,
    recording: bool,
    switch: Option<&SwitchStep>,
    fades: &ItemFades,
) -> FramePlan {
    let video = setup.video;
    let base = video.base();
    let scenes = &setup.scenes;
    let mut composed: Vec<(Canvas, Composition)> = Vec::new();
    let scene = |id: Option<SceneId>| {
        id.map_or_else(Composition::default, |id| compose(scenes, id, base, fades))
    };
    if recording || layout.shows(Canvas::Program) {
        if let Some(step) = switch {
            if let Some(moved) = &step.moved {
                composed.push((Canvas::Program, compose_moved(scenes, moved, base, fades)));
            } else if let Some(incoming) = step.frame.shows_incoming_only() {
                let shown = if incoming { step.to } else { step.from };
                composed.push((Canvas::Program, scene(shown)));
            } else {
                composed.push((Canvas::Outgoing, scene(step.from)));
                composed.push((Canvas::Incoming, scene(step.to)));
            }
        } else {
            composed.push((Canvas::Program, scene(scenes.on_air())));
        }
    }
    match layout.focus {
        Some(Focus::Source(source)) => composed.push((Canvas::Focus, alone(source, &video))),
        Some(Focus::Scene(id)) => composed.push((Canvas::Focus, scene(Some(id)))),
        None => {}
    }
    if layout.shows(Canvas::Preview) {
        composed.push((
            Canvas::Preview,
            scene(Some(scenes.preview.unwrap_or(scenes.program))),
        ));
    }
    let sizes: Vec<(Canvas, (u32, u32))> = layout
        .sized_canvases()
        .into_iter()
        .filter(|(canvas, _)| exists(scenes, *canvas))
        .map(|(canvas, size)| (canvas, (size.0.clamp(1, base.0), size.1.clamp(1, base.1))))
        .collect();
    for (canvas, _) in &sizes {
        match *canvas {
            Canvas::Scene(id) => composed.push((*canvas, scene(Some(id)))),
            Canvas::Source(source) => composed.push((*canvas, alone(source, &video))),
            _ => {}
        }
    }
    let roots: Vec<Nested> = composed
        .iter()
        .flat_map(|(_, c)| c.nested.iter().copied())
        .collect();
    FramePlan {
        base,
        rate: video.frame_rate(),
        nested: nested_layers(scenes, &roots, base, fades),
        canvases: composed.into_iter().map(|(c, x)| (c, x.draws)).collect(),
        sizes,
    }
}

fn exists(scenes: &SceneCollection, canvas: Canvas) -> bool {
    match canvas {
        Canvas::Scene(id) => scenes.scene(id).is_ok(),
        Canvas::Source(id) => scenes.source(id).is_ok(),
        _ => true,
    }
}

/// One source filling the whole canvas.
fn alone(source: SourceId, video: &rollive_setup::VideoSettings) -> Composition {
    let (width, height) = video.base();
    #[allow(
        clippy::cast_precision_loss,
        reason = "canvas sizes are far below 2^24"
    )]
    let fill = Transform::fill(width as f32, height as f32);
    Composition {
        draws: vec![Draw::new(source, fill)],
        nested: Vec::new(),
    }
}
