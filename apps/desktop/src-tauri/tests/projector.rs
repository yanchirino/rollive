use rollive_desktop::preview::{Layer, LayerKind, PreviewLayout, SwitchSteps, plan};
use rollive_desktop::projector::{
    LabelTexts, MultiviewLook, PROJECTOR_LABEL_PREFIX, ProjectorHub, TileLabels, default_geometry,
    fit, is_projector, label_layers, listed_scenes, monitor_choice, multiview_click, multiview_hit,
    projector_labels, projector_layout, safe_area_layers,
};
use rollive_render::{Canvas, ItemFades, Present, Rect};
use rollive_scene::{SceneCommand, SceneId, SourceId};
use rollive_setup::{
    MonitorId, MultiviewLayout, MultiviewPrefs, MultiviewTile, Projector, ProjectorKind,
    ProjectorPlacement, Setup, SetupKind, WindowGeometry,
};

const FULL_HD: (u32, u32) = (1920, 1080);

fn look(layout: MultiviewLayout, safe_area: bool, studio_mode: bool) -> MultiviewLook {
    MultiviewLook {
        prefs: MultiviewPrefs {
            layout,
            safe_area,
            ..MultiviewPrefs::default()
        },
        studio_mode,
    }
}

fn fills(layers: &[Present]) -> Vec<(u32, Rect)> {
    layers
        .iter()
        .filter_map(|l| match l {
            Present::Fill(colour, rect) => Some((*colour, *rect)),
            _ => None,
        })
        .collect()
}

fn canvases(layout: &PreviewLayout) -> Vec<Canvas> {
    layout
        .layers
        .iter()
        .filter_map(|l| match l {
            Present::Canvas(c, ..) => Some(*c),
            _ => None,
        })
        .collect()
}

#[test]
fn pictures_are_fitted_and_centred() {
    let wide = fit((1920, 1080), (1000, 1000));
    let near = |a: f32, b: f32| (a - b).abs() < 0.01;
    assert!(near(wide.x, 0.0) && near(wide.y, 218.75));
    assert!(near(wide.width, 1000.0) && near(wide.height, 562.5));
    assert!((fit((1920, 1080), (400, 100)).x - 111.111).abs() < 0.01);
}

#[test]
fn each_projector_kind_shows_its_canvas() {
    let mut setup = Setup::new("A", SetupKind::Stream, "Uno");
    let scene = setup.scenes.program;
    let source = SourceId::new();
    let plain = MultiviewLook::default();
    let layout = |kind| projector_layout(&setup, kind, FULL_HD, &plain);
    assert_eq!(canvases(&layout(ProjectorKind::Preview)), [Canvas::Preview]);
    assert_eq!(canvases(&layout(ProjectorKind::Program)), [Canvas::Program]);
    assert_eq!(
        canvases(&layout(ProjectorKind::Scene { scene })),
        [Canvas::Scene(scene)]
    );
    assert_eq!(
        canvases(&layout(ProjectorKind::Source { source })),
        [Canvas::Source(source)]
    );
    assert!(matches!(
        layout(ProjectorKind::Program).layers[0],
        Present::Fill(0x0000_00ff, _)
    ));
    let second = setup.scenes.add_scene("Dos");
    let top8 = look(MultiviewLayout::HorizontalTop8, false, false);
    let multi = projector_layout(&setup, ProjectorKind::Multiview, FULL_HD, &top8);
    assert_eq!(
        canvases(&multi),
        [
            Canvas::Preview,
            Canvas::Program,
            Canvas::Scene(scene),
            Canvas::Scene(second)
        ]
    );
    let cell = multi
        .layers
        .iter()
        .find_map(|l| match l {
            Present::Canvas(Canvas::Scene(s), cell, _) if *s == scene => Some(*cell),
            _ => None,
        })
        .unwrap();
    assert_eq!((cell.x, cell.y, cell.width), (6.0, 546.0, 468.0));
    assert_eq!(listed_scenes(&setup), [scene, second]);
}

#[test]
fn vertical_scenes_project_upright() {
    let mut setup = Setup::new("A", SetupKind::Stream, "Uno");
    setup.scenes.create_vertical(FULL_HD, &[]).unwrap();
    let main = ProjectorKind::Scene {
        scene: setup.scenes.program,
    };
    let scene = setup.scenes.vertical.unwrap().program;
    let upright = ProjectorKind::Scene { scene };
    let layout = projector_layout(&setup, upright, FULL_HD, &MultiviewLook::default());
    let Present::Canvas(canvas, area, None) = layout.layers[1] else {
        unreachable!();
    };
    assert_eq!(canvas, Canvas::VerticalScene(scene));
    assert_eq!((area.x, area.width, area.height), (656.25, 607.5, 1080.0));
    let twice = layout.with(std::slice::from_ref(&layout));
    let (steps, fades) = (SwitchSteps::default(), ItemFades::default());
    let frame = plan(&setup, &twice, false, &steps, &fades);
    assert_eq!(frame.sizes, [(canvas, (1080, 1920))]);
    assert_eq!(frame.canvases.len(), 1);
    let window = default_geometry(Some(&setup), upright);
    assert!(window.height > window.width);
    for (setup, kind) in [(Some(&setup), main), (None, upright)] {
        let window = default_geometry(setup, kind);
        assert!(window.width > window.height);
    }
}

#[test]
fn shown_scene_canvases_are_planned_at_their_size() {
    let setup = Setup::new("A", SetupKind::Stream, "Uno");
    let scene = setup.scenes.program;
    let layer = |kind, width| Layer {
        kind,
        x: 0.0,
        y: 0.0,
        width,
        height: width / 2.0,
        clip: None,
    };
    let layout = PreviewLayout::from_layers(
        &[
            layer(LayerKind::SceneCanvas { scene }, 100.0),
            layer(LayerKind::SceneCanvas { scene }, 120.0),
            layer(
                LayerKind::SceneCanvas {
                    scene: SceneId::new(),
                },
                50.0,
            ),
            layer(
                LayerKind::SourceCanvas {
                    source: SourceId::new(),
                },
                5000.0,
            ),
            layer(LayerKind::Program, 10.0),
        ],
        2.0,
    );
    assert_eq!(
        layout.sized_canvases()[0],
        (Canvas::Scene(scene), (240, 120))
    );
    let frame = plan(
        &setup,
        &layout,
        false,
        &SwitchSteps::default(),
        &ItemFades::default(),
    );
    assert_eq!(frame.sizes, [(Canvas::Scene(scene), (240, 120))]);
    assert!(
        frame
            .canvases
            .iter()
            .any(|(c, _)| *c == Canvas::Scene(scene))
    );
    let merged = PreviewLayout::default().with(std::slice::from_ref(&layout));
    assert_eq!(merged.layers.len(), layout.layers.len());
}

#[test]
fn saved_projectors_find_their_display_by_name_then_position() {
    let screen = |name: &str, x| MonitorId {
        name: name.into(),
        x,
        y: 0,
    };
    let available = [screen("Interno", 0), screen("Externo", 1920)];
    assert_eq!(monitor_choice(&screen("Externo", 0), &available), Some(1));
    assert_eq!(monitor_choice(&screen("Otro", 1920), &available), Some(1));
    assert_eq!(monitor_choice(&screen("", 0), &available), Some(0));
    assert_eq!(monitor_choice(&screen("Otro", 5000), &available), None);
}

#[test]
fn the_hub_tracks_open_projector_windows() {
    let hub = ProjectorHub::default();
    assert!(hub.instance().is_none());
    let first = format!("{PROJECTOR_LABEL_PREFIX}{}", hub.next_id());
    assert!(is_projector(&first) && !is_projector("main"));
    assert_ne!(hub.next_id(), 1);
    let projector = Projector {
        kind: ProjectorKind::Multiview,
        placement: ProjectorPlacement::Window(WindowGeometry {
            x: 0,
            y: 0,
            width: 640,
            height: 360,
        }),
    };
    hub.open(&first, projector.clone(), (640, 360));
    hub.resize(&first, (800, 450));
    hub.resize("missing", (1, 1));
    let screen = ProjectorPlacement::Monitor(MonitorId {
        name: "Externo".into(),
        x: 1920,
        y: 0,
    });
    hub.place(&first, screen.clone());
    hub.place("missing", screen.clone());
    assert_eq!(hub.views()[0].size, (800, 450));
    assert_eq!(hub.projectors()[0].placement, screen);
    assert_eq!(hub.labels(), std::slice::from_ref(&first));
    assert_eq!(hub.take_surfaces().len(), 0);
    assert_eq!(hub.close(&first).unwrap().kind, ProjectorKind::Multiview);
    assert!(hub.close(&first).is_none());
    assert_eq!(hub.take_closed(), [first.clone(), first]);
    assert_eq!(hub.projectors(), Vec::new());
}

#[test]
fn the_hub_keeps_the_tile_labels_the_webview_sends() {
    let hub = ProjectorHub::default();
    assert_eq!(hub.tile_labels(), TileLabels::default());
    let labels = TileLabels {
        preview: "Preview".into(),
        program: "Program".into(),
    };
    hub.set_tile_labels(labels.clone());
    assert_eq!(hub.tile_labels(), labels);
}

#[test]
fn the_multiview_frames_program_and_preview_and_draws_safe_areas() {
    let mut setup = Setup::new("A", SetupKind::Stream, "Uno");
    let cued = setup.scenes.add_scene("Dos");
    setup.scenes.preview = Some(cued);
    let layers = |look: &MultiviewLook| {
        projector_layout(&setup, ProjectorKind::Multiview, FULL_HD, look).layers
    };
    let tallies = |look: &MultiviewLook| {
        fills(&layers(look))
            .into_iter()
            .map(|(colour, _)| colour)
            .filter(|c| *c != 0x0000_00ff)
            .collect::<Vec<_>>()
    };
    let program_tally = 0xd000_00ff;
    let preview_tally = 0x00d0_00ff;
    let top8 = MultiviewLayout::HorizontalTop8;
    assert_eq!(tallies(&look(top8, false, false)), [program_tally]);
    assert_eq!(
        tallies(&look(top8, false, true)),
        [program_tally, preview_tally]
    );
    let (_, cell) = fills(&layers(&look(top8, false, true)))[1];
    assert_eq!((cell.x, cell.y, cell.width), (0.0, 540.0, 480.0));
    let with_areas = fills(&layers(&look(top8, true, false))).len();
    assert_eq!(
        with_areas - tallies(&look(top8, false, false)).len() - 1,
        15
    );
    let scenes_only = look(MultiviewLayout::ScenesOnly4, true, false);
    assert_eq!(
        fills(&layers(&scenes_only)).len(),
        2,
        "no preview, no safe areas"
    );
    assert!(
        layers(&look(top8, false, false))
            .iter()
            .all(|l| !matches!(l, Present::Overlay(..)))
    );
}

#[test]
fn safe_areas_frame_the_picture_at_fixed_insets() {
    let area = Rect {
        x: 100.0,
        y: 0.0,
        width: 1000.0,
        height: 540.0,
    };
    let lines = safe_area_layers(area);
    assert_eq!(lines.len(), 15);
    let rects: Vec<Rect> = fills(&lines).into_iter().map(|(_, r)| r).collect();
    let near = |a: f32, b: f32| (a - b).abs() < 0.01;
    assert!(near(rects[0].x, 135.0) && near(rects[0].y, 18.9) && near(rects[0].width, 930.0));
    assert!(near(rects[0].height, 1.0));
    assert!(near(rects[4].x, 150.0) && near(rects[4].y, 27.0));
    assert!(near(rects[8].x, 262.5) && near(rects[8].width, 675.0));
    assert!(near(rects[12].x, 100.0) && near(rects[12].y, 270.0) && near(rects[12].width, 100.0));
    assert!(near(rects[13].x, 600.0) && near(rects[13].height, 54.0));
    assert!(near(rects[14].x, 1000.0));
    assert!(fills(&lines).iter().all(|(c, _)| *c == 0xd0d0_d0ff));
}

#[test]
fn labels_name_preview_program_and_scenes_with_the_given_tile_labels() {
    let mut setup = Setup::new("A", SetupKind::Stream, "Uno");
    setup.scenes.add_scene("Dos");
    let top8 = look(MultiviewLayout::HorizontalTop8, false, false);
    let tiles = TileLabels {
        preview: "P".into(),
        program: "Q".into(),
    };
    let texts = |look: &MultiviewLook, tiles: &TileLabels| {
        projector_labels(&setup, ProjectorKind::Multiview, FULL_HD, look, tiles)
            .into_iter()
            .map(|s| s.text)
            .collect::<Vec<_>>()
    };
    assert_eq!(texts(&top8, &tiles), ["P", "Q", "Uno", "Dos"]);
    assert_eq!(texts(&top8, &TileLabels::default()), ["Uno", "Dos"]);
    let hidden = MultiviewLook {
        prefs: MultiviewPrefs {
            labels: false,
            ..top8.prefs
        },
        ..top8
    };
    assert_eq!(texts(&hidden, &tiles), Vec::<String>::new());
    let none = projector_labels(&setup, ProjectorKind::Program, FULL_HD, &top8, &tiles);
    assert_eq!(none.len(), 0);
    let spots = projector_labels(&setup, ProjectorKind::Multiview, FULL_HD, &top8, &tiles);
    assert_eq!(spots[2].cell.y, 546.0);
    assert_eq!(tiles.of(MultiviewTile::Scene { index: 0 }), None);
}

#[test]
fn a_label_sits_centred_at_the_bottom_of_its_cell() {
    let cell = Rect {
        x: 0.0,
        y: 0.0,
        width: 1000.0,
        height: 500.0,
    };
    let [
        Present::Fill(0x0000_0033, backdrop),
        Present::Overlay(9, text),
    ] = label_layers(cell, 9, (200, 80))
    else {
        unreachable!();
    };
    assert_eq!((text.width, text.height), (100.0, 40.0));
    assert_eq!(text.x, 450.0);
    assert_eq!(text.y, 500.0 * 0.97 - 40.0 - 5.0);
    assert_eq!((backdrop.x, backdrop.width), (445.0, 110.0));
    let [_, Present::Overlay(_, wide)] = label_layers(cell, 9, (100_000, 10)) else {
        unreachable!();
    };
    assert_eq!(wide.width, 1000.0, "never wider than its cell");
}

#[test]
fn label_pictures_are_drawn_once_and_dropped_when_unused() {
    let mut texts = LabelTexts::default();
    let (id, size, picture) = texts.get("Programa").unwrap();
    let picture = picture.unwrap();
    assert_eq!(size, (picture.width, picture.height));
    assert!(picture.rgba.iter().skip(3).step_by(4).any(|a| *a > 0));
    let (again, _, none) = texts.get("Programa").unwrap();
    assert_eq!(again, id);
    assert!(none.is_none());
    let (other, _, _) = texts.get("Uno").unwrap();
    assert_ne!(other, id);
    assert_eq!(texts.retain(&["Uno"]), [other]);
    let (redrawn, _, picture) = texts.get("Programa").unwrap();
    assert!(redrawn != id && picture.is_some());
}

#[test]
fn clicks_select_or_take_the_scene_under_them() {
    let mut setup = Setup::new("A", SetupKind::Stream, "Uno");
    let program = setup.scenes.program;
    let second = setup.scenes.add_scene("Dos");
    let top8 = MultiviewLayout::HorizontalTop8;
    assert_eq!(
        multiview_hit(&setup, top8, FULL_HD, (700.0, 700.0)),
        Some(second)
    );
    assert_eq!(
        multiview_hit(&setup, top8, FULL_HD, (100.0, 700.0)),
        Some(program)
    );
    assert_eq!(
        multiview_hit(&setup, top8, FULL_HD, (100.0, 100.0)),
        None,
        "preview"
    );
    assert_eq!(
        multiview_hit(&setup, top8, FULL_HD, (1500.0, 700.0)),
        None,
        "empty cell"
    );
    let on_second = (700.0, 700.0);
    let click =
        |look: &MultiviewLook, point, double| multiview_click(&setup, look, FULL_HD, point, double);
    let plain = look(top8, false, false);
    let studio = look(top8, false, true);
    assert_eq!(
        click(&plain, on_second, false),
        Some(SceneCommand::SetProgram { scene: second })
    );
    assert_eq!(click(&plain, (100.0, 700.0), false), None, "already on air");
    assert_eq!(click(&plain, on_second, true), None);
    assert_eq!(
        click(&studio, on_second, false),
        Some(SceneCommand::SetPreview {
            scene: Some(second)
        })
    );
    assert_eq!(
        click(&studio, on_second, true),
        Some(SceneCommand::Take { scene: second })
    );
    let off = MultiviewLook {
        prefs: MultiviewPrefs {
            click_to_switch: false,
            ..studio.prefs
        },
        ..studio
    };
    assert_eq!(click(&off, on_second, false), None);
    setup.scenes.preview = Some(second);
    assert_eq!(
        multiview_click(&setup, &studio, FULL_HD, on_second, false),
        None,
        "already cued"
    );
}

#[test]
fn minimized_or_empty_projectors_are_not_shown() {
    let hub = ProjectorHub::default();
    let label = format!("{PROJECTOR_LABEL_PREFIX}{}", hub.next_id());
    let projector = Projector {
        kind: ProjectorKind::Program,
        placement: ProjectorPlacement::Window(WindowGeometry {
            x: 0,
            y: 0,
            width: 640,
            height: 360,
        }),
    };
    hub.open(&label, projector.clone(), (640, 360));
    assert!(hub.views()[0].shown);
    hub.set_shown(&label, false);
    hub.set_shown("missing", false);
    assert!(!hub.views()[0].shown);
    hub.set_shown(&label, true);
    hub.resize(&label, (0, 0));
    assert!(!hub.views()[0].shown);
    hub.resize(&label, (640, 360));
    assert!(hub.views()[0].shown);
    hub.set_shown(&label, false);
    hub.close(&label);
    hub.open(&label, projector, (640, 360));
    assert!(hub.views()[0].shown, "a reopened window starts shown");
}
