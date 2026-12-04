mod support;

use rollive_render::{
    Canvas, Compositor, Draw, Gpu, ItemFades, Present, Rect, compose, nested_layers,
};
use rollive_scene::{
    Alignment, BlendMethod, Bounds, Crop, SceneCollection, SceneId, SourceId, SourceKind, Transform,
};
use support::pixel;

const SIZE: (u32, u32) = (64, 32);
const RED: u32 = 0xff00_00ff;
const BLUE: u32 = 0x0000_ffff;

fn compositor() -> Compositor {
    Compositor::new(Gpu::headless().expect("gpu available"), SIZE)
}

fn draws(scenes: &SceneCollection, scene: SceneId) -> Vec<Draw> {
    compose(scenes, scene, SIZE, &ItemFades::default()).draws
}

fn whole() -> Rect {
    Rect {
        x: 0.0,
        y: 0.0,
        width: 64.0,
        height: 32.0,
    }
}

#[test]
fn colours_draw_at_their_own_size() {
    let mut scenes = SceneCollection::new("A");
    let s = scenes.program;
    let bg = scenes.add_source(s, "bg", SourceKind::color()).unwrap();
    let box_ = scenes.add_source(s, "box", SourceKind::color()).unwrap();
    let mut c = compositor();
    c.set_color(bg, RED, SIZE);
    c.set_color(box_, BLUE, (32, 32));
    c.render(Canvas::Program, &draws(&scenes, s));
    assert_eq!(pixel(&mut c, Canvas::Program, 8, 8), [0, 0, 255, 255]);
    assert_eq!(pixel(&mut c, Canvas::Program, 48, 8), [255, 0, 0, 255]);
    let mut sizes = c.source_sizes();
    sizes.sort_by_key(|(_, size)| size.0);
    assert_eq!(sizes, [(box_, (32, 32)), (bg, SIZE)]);
}

#[test]
fn sources_without_texture_are_skipped_and_retain_drops() {
    let mut scenes = SceneCollection::new("A");
    let s = scenes.program;
    let id = scenes.add_source(s, "bg", SourceKind::color()).unwrap();
    let mut c = compositor();
    c.set_color(id, RED, SIZE);
    c.retain_sources(&[]);
    c.render(Canvas::Preview, &draws(&scenes, s));
    assert_eq!(pixel(&mut c, Canvas::Preview, 1, 1), [0, 0, 0, 255]);
}

#[test]
fn presents_canvas_into_another_target_and_resizes() {
    let mut c = compositor();
    c.resize(SIZE);
    assert_eq!(c.size(), SIZE);
    let format = c.canvas_format();
    let target = c.gpu().device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: 64,
            height: 32,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    let placement = Rect {
        width: 32.0,
        ..whole()
    };
    c.set_overlay(7, (2, 2), &[255_u8; 16]);
    c.set_overlay(8, (2, 2), &[255_u8; 16]);
    c.retain_overlays(&[7]);
    c.present(
        &view,
        format,
        (64.0, 32.0),
        &[
            Present::Fill(BLUE, placement),
            Present::Fill(BLUE, placement),
            Present::Overlay(7, placement),
            Present::Overlay(8, placement),
            Present::Canvas(Canvas::Program, placement, None),
            Present::Canvas(
                Canvas::Program,
                placement,
                Some(Rect {
                    x: 8.0,
                    ..placement
                }),
            ),
        ],
    );
    c.resize((16, 16));
    assert_eq!(c.size(), (16, 16));
}

#[test]
fn uploads_arbitrary_pixels_at_their_native_size() {
    let mut scenes = SceneCollection::new("A");
    let s = scenes.program;
    let image = SourceKind::Image(rollive_scene::ImageSettings::default());
    let img = scenes.add_source(s, "img", image).unwrap();
    let mut c = compositor();
    let green = [0_u8, 255, 0, 255].repeat(4);
    c.set_pixels(img, (2, 2), &green);
    assert_eq!(c.source_sizes(), [(img, (2, 2))]);
    c.clear_source(img);
    assert_eq!(c.source_sizes().len(), 0);
    c.set_pixels(img, (2, 2), &green);
    c.render(Canvas::Program, &draws(&scenes, s));
    assert_eq!(pixel(&mut c, Canvas::Program, 1, 1), [0, 255, 0, 255]);
    assert_eq!(pixel(&mut c, Canvas::Program, 4, 16), [0, 0, 0, 255]);
}

#[test]
fn reads_canvas_back_to_cpu() {
    let mut scenes = SceneCollection::new("A");
    let s = scenes.program;
    let id = scenes.add_source(s, "bg", SourceKind::color()).unwrap();
    let mut c = compositor();
    c.set_color(id, BLUE, SIZE);
    c.render(Canvas::Program, &draws(&scenes, s));
    let frame = c.read_canvas(Canvas::Program).unwrap();
    assert_eq!((frame.width, frame.height), SIZE);
    assert_eq!(frame.rgba.len(), (SIZE.0 * SIZE.1 * 4) as usize);
    assert_eq!(&frame.rgba[..4], &[0, 0, 255, 255]);
}

#[test]
fn blends_outgoing_over_program_and_overlays_without_clearing() {
    let mut scenes = SceneCollection::new("A");
    let s = scenes.program;
    let red = scenes.add_source(s, "red", SourceKind::color()).unwrap();
    let b = scenes.add_scene("B");
    let blue = scenes.add_source(b, "blue", SourceKind::color()).unwrap();
    let mut c = compositor();
    c.set_color(red, RED, SIZE);
    c.set_color(blue, BLUE, SIZE);
    c.render(Canvas::Program, &draws(&scenes, b));
    c.render(Canvas::Outgoing, &draws(&scenes, s));
    c.blend(Canvas::Program, Canvas::Outgoing, 0.0);
    assert_eq!(pixel(&mut c, Canvas::Program, 4, 4), [0, 0, 255, 255]);
    c.blend(Canvas::Program, Canvas::Outgoing, 0.5);
    let [r, _, bl, _] = pixel(&mut c, Canvas::Program, 4, 4);
    assert!(r > 100 && bl > 100);
    c.blend(Canvas::Program, Canvas::Outgoing, 1.0);
    assert_eq!(pixel(&mut c, Canvas::Program, 4, 4), [255, 0, 0, 255]);
    c.set_color(blue, BLUE, (32, 32));
    c.overlay(Canvas::Program, &draws(&scenes, b));
    assert_eq!(pixel(&mut c, Canvas::Program, 8, 8), [0, 0, 255, 255]);
    assert_eq!(pixel(&mut c, Canvas::Program, 48, 8), [255, 0, 0, 255]);
    let stretched = Draw::stretched(blue, whole());
    c.overlay(Canvas::Program, &[stretched]);
    assert_eq!(pixel(&mut c, Canvas::Program, 48, 8), [0, 0, 255, 255]);
}

#[test]
fn live_frames_overwrite_the_same_texture_until_the_size_changes() {
    let mut scenes = SceneCollection::new("A");
    let s = scenes.program;
    let camera = SourceKind::Camera {
        device_id: String::new(),
        format: rollive_scene::CameraFormat::default(),
        buffering: true,
    };
    let cam = scenes.add_source(s, "cam", camera).unwrap();
    let mut c = compositor();
    let frame = draws(&scenes, s);
    c.set_pixels(cam, (2, 2), &[255, 0, 0, 255].repeat(4));
    c.set_pixels(cam, (2, 2), &[0, 0, 255, 255].repeat(4));
    c.render(Canvas::Program, &frame);
    assert_eq!(pixel(&mut c, Canvas::Program, 0, 0), [0, 0, 255, 255]);
    c.set_pixels(cam, (1, 1), &[255, 0, 0, 255]);
    c.render(Canvas::Program, &frame);
    assert_eq!(pixel(&mut c, Canvas::Program, 0, 0), [255, 0, 0, 255]);
}

#[test]
fn a_nested_scene_turns_and_crops_as_one_picture() {
    let mut scenes = SceneCollection::new("Outer");
    let outer = scenes.program;
    let inner = scenes.add_scene("Inner");
    let left = scenes
        .add_source(inner, "left", SourceKind::color())
        .unwrap();
    let right = scenes
        .add_source(inner, "right", SourceKind::color())
        .unwrap();
    let right_item = scenes.scene(inner).unwrap().items[1].id;
    let half = Transform {
        x: 32.0,
        ..Transform::native()
    };
    scenes.set_transform(inner, right_item, half).unwrap();
    scenes
        .add_source(outer, "nested", SourceKind::Scene { scene: inner })
        .unwrap();
    let nested_item = scenes.scene(outer).unwrap().items[0].id;
    let turned = Transform {
        x: 32.0,
        y: 16.0,
        rotation: 180.0,
        pos_align: Alignment::CENTER,
        crop: Crop {
            left: 32.0,
            ..Crop::default()
        },
        ..Transform::native()
    };
    scenes.set_transform(outer, nested_item, turned).unwrap();
    let mut c = compositor();
    c.set_color(left, RED, (32, 32));
    c.set_color(right, BLUE, (32, 32));
    let fades = ItemFades::default();
    let composition = compose(&scenes, outer, SIZE, &fades);
    c.render_nested(&nested_layers(&scenes, &composition.nested, SIZE, &fades));
    c.render(Canvas::Program, &composition.draws);
    assert_eq!(pixel(&mut c, Canvas::Program, 28, 16), [0, 0, 255, 255]);
    assert_eq!(pixel(&mut c, Canvas::Program, 2, 16), [0, 0, 0, 255]);
    assert_eq!(pixel(&mut c, Canvas::Program, 60, 16), [0, 0, 0, 255]);
    c.render_nested(&[]);
    assert!(c.source_sizes().iter().all(|(_, size)| *size != SIZE));
}

#[test]
fn blending_without_srgb_mixes_the_encoded_values() {
    let mut scenes = SceneCollection::new("A");
    let s = scenes.program;
    let bg = scenes.add_source(s, "bg", SourceKind::color()).unwrap();
    let top = scenes.add_source(s, "top", SourceKind::color()).unwrap();
    let item = scenes.scene(s).unwrap().items[1].id;
    let mut c = compositor();
    c.set_color(bg, 0x0000_00ff, SIZE);
    c.set_color(top, 0xffff_ff80, SIZE);
    c.render(Canvas::Program, &draws(&scenes, s));
    let linear = pixel(&mut c, Canvas::Program, 4, 4)[0];
    scenes
        .edit_item(s, item, |i| i.blend_method = BlendMethod::SrgbOff)
        .unwrap();
    c.render(Canvas::Program, &draws(&scenes, s));
    let encoded = pixel(&mut c, Canvas::Program, 4, 4)[0];
    assert!(linear > encoded + 40, "{linear} vs {encoded}");
    assert!((120..=136).contains(&encoded));
}

#[test]
fn a_fading_item_is_drawn_part_transparent() {
    let mut scenes = SceneCollection::new("A");
    let s = scenes.program;
    let red = scenes.add_source(s, "red", SourceKind::color()).unwrap();
    let mut c = compositor();
    c.set_color(red, RED, SIZE);
    let draw = Draw {
        alpha: 0.0,
        ..draws(&scenes, s)[0]
    };
    c.render(Canvas::Program, &[draw]);
    assert_eq!(pixel(&mut c, Canvas::Program, 4, 4), [0, 0, 0, 255]);
}

#[test]
fn stretched_boxes_place_colours_anywhere() {
    let mut scenes = SceneCollection::new("A");
    let s = scenes.program;
    let red = scenes.add_source(s, "red", SourceKind::color()).unwrap();
    let item = scenes.scene(s).unwrap().items[0].id;
    let boxed = Transform {
        x: 32.0,
        bounds: Bounds::Stretch,
        ..Transform::fill(32.0, 32.0)
    };
    scenes.set_transform(s, item, boxed).unwrap();
    let mut c = compositor();
    c.set_color(red, RED, (1, 1));
    c.render(Canvas::Program, &draws(&scenes, s));
    assert_eq!(pixel(&mut c, Canvas::Program, 8, 8), [0, 0, 0, 255]);
    assert_eq!(pixel(&mut c, Canvas::Program, 40, 8), [255, 0, 0, 255]);
}

fn bgra_texture(c: &Compositor, bgra: &[u8]) -> wgpu::Texture {
    use wgpu::util::DeviceExt;
    let gpu = c.gpu();
    gpu.device.create_texture_with_data(
        &gpu.queue,
        &wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: 2,
                height: 2,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Bgra8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        },
        wgpu::util::TextureDataOrder::LayerMajor,
        bgra,
    )
}

#[test]
fn premultiplied_textures_show_like_their_straight_pixels() {
    let mut scenes = SceneCollection::new("A");
    let s = scenes.program;
    let image = SourceKind::Image(rollive_scene::ImageSettings::default());
    let img = scenes.add_source(s, "img", image).unwrap();
    let mut c = compositor();
    let red = bgra_texture(&c, &[0_u8, 0, 255, 255].repeat(4));
    c.set_premultiplied(img, &red);
    assert_eq!(c.source_sizes(), [(img, (2, 2))]);
    c.render(Canvas::Program, &draws(&scenes, s));
    assert_eq!(pixel(&mut c, Canvas::Program, 1, 1), [255, 0, 0, 255]);

    let half = bgra_texture(&c, &[0_u8, 64, 128, 128].repeat(4));
    c.set_premultiplied(img, &half);
    c.render(Canvas::Program, &draws(&scenes, s));
    let gpu = pixel(&mut c, Canvas::Program, 1, 1);
    c.set_pixels(img, (2, 2), &[255_u8, 128, 0, 128].repeat(4));
    c.render(Canvas::Program, &draws(&scenes, s));
    let cpu = pixel(&mut c, Canvas::Program, 1, 1);
    for (g, c) in gpu.iter().zip(cpu) {
        assert!(g.abs_diff(c) <= 2, "{gpu:?} vs {cpu:?}");
    }
    c.set_premultiplied(img, &half);
    c.render(Canvas::Program, &draws(&scenes, s));
    assert_eq!(pixel(&mut c, Canvas::Program, 1, 1), gpu);
}

#[test]
fn unchanged_canvases_keep_their_pixels_until_a_source_changes() {
    let mut scenes = SceneCollection::new("A");
    let s = scenes.program;
    let id = scenes.add_source(s, "bg", SourceKind::color()).unwrap();
    let mut c = compositor();
    c.set_color(id, RED, SIZE);
    c.render(Canvas::Program, &draws(&scenes, s));
    let drawn = c.revision();
    c.render(Canvas::Program, &draws(&scenes, s));
    assert_eq!(c.revision(), drawn);
    let generation = c.generation(id);
    c.set_color(id, BLUE, SIZE);
    assert_ne!(c.generation(id), generation);
    c.render(Canvas::Program, &draws(&scenes, s));
    assert_ne!(c.revision(), drawn);
    assert_eq!(pixel(&mut c, Canvas::Program, 1, 1), [0, 0, 255, 255]);
    let moved = c.revision();
    let item = scenes.scene(s).unwrap().items[0].id;
    let shifted = Transform {
        x: 32.0,
        ..Transform::native()
    };
    scenes.set_transform(s, item, shifted).unwrap();
    c.render(Canvas::Program, &draws(&scenes, s));
    assert_ne!(c.revision(), moved);
    assert_eq!(pixel(&mut c, Canvas::Program, 1, 1), [0, 0, 0, 255]);
}

#[test]
fn a_canvas_painted_over_is_rendered_again() {
    let mut scenes = SceneCollection::new("A");
    let s = scenes.program;
    let bg = scenes.add_source(s, "bg", SourceKind::color()).unwrap();
    let mut c = compositor();
    let top = SourceId::new();
    c.set_color(bg, RED, SIZE);
    c.set_color(top, BLUE, SIZE);
    c.render(Canvas::Program, &draws(&scenes, s));
    c.overlay(Canvas::Program, &[Draw::stretched(top, whole())]);
    c.render(Canvas::Program, &draws(&scenes, s));
    assert_eq!(pixel(&mut c, Canvas::Program, 1, 1), [255, 0, 0, 255]);
    c.render(Canvas::Preview, &[Draw::stretched(top, whole())]);
    c.blend(Canvas::Program, Canvas::Preview, 1.0);
    c.render(Canvas::Program, &draws(&scenes, s));
    assert_eq!(pixel(&mut c, Canvas::Program, 1, 1), [255, 0, 0, 255]);
}

#[test]
fn unchanged_nested_scenes_are_not_drawn_again() {
    let mut scenes = SceneCollection::new("Outer");
    let outer = scenes.program;
    let inner = scenes.add_scene("Inner");
    let colour = scenes.add_source(inner, "c", SourceKind::color()).unwrap();
    scenes
        .add_source(outer, "nested", SourceKind::Scene { scene: inner })
        .unwrap();
    let mut c = compositor();
    c.set_color(colour, RED, SIZE);
    let fades = ItemFades::default();
    let composition = compose(&scenes, outer, SIZE, &fades);
    let layers = nested_layers(&scenes, &composition.nested, SIZE, &fades);
    c.render_nested(&layers);
    c.render(Canvas::Program, &composition.draws);
    let drawn = c.revision();
    c.render_nested(&layers);
    c.render(Canvas::Program, &composition.draws);
    assert_eq!(c.revision(), drawn);
    c.set_color(colour, BLUE, SIZE);
    c.render_nested(&layers);
    c.render(Canvas::Program, &composition.draws);
    assert_eq!(pixel(&mut c, Canvas::Program, 1, 1), [0, 0, 255, 255]);
}
