use rollive_scene::{SceneCollection, SourceId};

use super::compose::compose;
use super::draw::Draw;
use super::item_fades::ItemFades;
use super::nested::Nested;

/// Every texture `roots` need, each composed once and ordered so a texture comes after the ones
/// it shows.
pub fn nested_layers(
    collection: &SceneCollection,
    roots: &[Nested],
    canvas: (u32, u32),
    fades: &ItemFades,
) -> Vec<(Nested, Vec<Draw>)> {
    let mut out = Vec::new();
    let mut visited = Vec::new();
    for root in roots {
        visit(collection, *root, canvas, fades, &mut visited, &mut out);
    }
    out
}

fn visit(
    collection: &SceneCollection,
    nested: Nested,
    canvas: (u32, u32),
    fades: &ItemFades,
    visited: &mut Vec<SourceId>,
    out: &mut Vec<(Nested, Vec<Draw>)>,
) {
    if visited.contains(&nested.source) {
        return;
    }
    visited.push(nested.source);
    let composition = compose(collection, nested.scene, canvas, fades);
    for child in composition.nested {
        visit(collection, child, canvas, fades, visited, out);
    }
    out.push((nested, composition.draws));
}
