use rollive_scene::{
    Affine, BlendMethod, BlendMode, Bounds, Crop, MovedItem, ScaleFilter, SceneCollection, SceneId,
    SceneItem, SourceKind, item_matrix,
};

use super::composition::Composition;
use super::draw::Draw;
use super::item_fades::ItemFades;
use super::nested::Nested;

/// `scene`'s draws: groups expand into their items under the group's matrix, while nested scenes,
/// and groups whose crop, scaling or blending need it, become textures to render first.
/// Items still waiting for their old layout to convert are left out.
pub fn compose(
    collection: &SceneCollection,
    scene: SceneId,
    canvas: (u32, u32),
    fades: &ItemFades,
) -> Composition {
    let mut out = Composition::default();
    let context = Context {
        collection,
        canvas,
        fades,
    };
    context.push(scene, Affine::IDENTITY, 1.0, &mut out);
    out
}

/// Like `compose`, for a move transition's frame: each item at its own opacity.
pub fn compose_moved(
    collection: &SceneCollection,
    items: &[MovedItem],
    canvas: (u32, u32),
    fades: &ItemFades,
) -> Composition {
    let mut out = Composition::default();
    let context = Context {
        collection,
        canvas,
        fades,
    };
    for moved in items {
        context.push_item(&moved.item, Affine::IDENTITY, moved.opacity, &mut out);
    }
    out
}

struct Context<'a> {
    collection: &'a SceneCollection,
    canvas: (u32, u32),
    fades: &'a ItemFades,
}

impl Context<'_> {
    fn push(&self, scene: SceneId, parent: Affine, alpha: f32, out: &mut Composition) {
        let Ok(scene) = self.collection.composed_scene(scene) else {
            return;
        };
        for item in &scene.items {
            self.push_item(item, parent, alpha, out);
        }
    }

    fn push_item(&self, item: &SceneItem, parent: Affine, alpha: f32, out: &mut Composition) {
        let (collection, canvas, fades) = (self.collection, self.canvas, self.fades);
        let Some(opacity) = fades.opacity(item) else {
            return;
        };
        let Ok(source) = collection.source(item.source) else {
            return;
        };
        if item.transform.pending.is_some() {
            return;
        }
        let alpha = alpha * opacity;
        let nested = |scene, size| Nested {
            source: source.id,
            scene,
            size,
        };
        match source.kind {
            SourceKind::Group {
                scene,
                width,
                height,
            } if !needs_texture(item) => {
                let matrix = item_matrix(&item.transform, (width, height)).draw;
                self.push(scene, matrix.then(parent), alpha, out);
            }
            SourceKind::Group {
                scene,
                width,
                height,
            } => {
                out.nested.push(nested(scene, (width, height)));
                out.draws.push(Draw::item(item, parent, alpha));
            }
            SourceKind::Scene { scene } => {
                out.nested.push(nested(scene, canvas));
                out.draws.push(Draw::item(item, parent, alpha));
            }
            ref kind if kind.has_video() => out.draws.push(Draw::item(item, parent, alpha)),
            _ => {}
        }
    }
}

/// A group draws its items straight onto the canvas unless something must apply to them as one
/// picture.
fn needs_texture(item: &SceneItem) -> bool {
    let t = &item.transform;
    let crops_to_bounds = t.crop_to_bounds
        && matches!(
            t.bounds,
            Bounds::Fill | Bounds::ScaleToWidth | Bounds::ScaleToHeight
        );
    t.crop != Crop::default()
        || crops_to_bounds
        || item.scale_filter != ScaleFilter::Disable
        || item.blend_mode != BlendMode::Normal
        || item.blend_method == BlendMethod::SrgbOff
}
