#![allow(
    clippy::cast_precision_loss,
    reason = "canvas sizes are far below 2^24"
)]

use crate::collection::SceneCollection;
use crate::move_geometry::{between, matched, placed, zoomed};
use crate::move_layer::MoveLayer;
use crate::move_settings::MoveSettings;
use crate::move_side::MoveSide;
use crate::moved_item::MovedItem;
use crate::scene_id::SceneId;
use crate::scene_item::SceneItem;
use crate::source_kind::SourceKind;
use crate::source_size::SourceSize;
use crate::transform::Transform;

/// An item of one scene with the pixel size of its source, when known.
type Placed = (SceneItem, Option<(u32, u32)>);

/// What a move transition draws, worked out once when it starts: which items of the leaving
/// scene become which of the incoming one, which only appear or disappear, and the drawing
/// order before and after the switch point.
#[derive(Debug, Clone)]
pub struct MovePlan {
    settings: MoveSettings,
    canvas: (f32, f32),
    /// The leaving and the incoming item's layouts, brought to comparable terms.
    pairs: Vec<(SceneItem, SceneItem)>,
    appearing: Vec<Placed>,
    disappearing: Vec<Placed>,
    before: Vec<MoveLayer>,
    after: Vec<MoveLayer>,
}

impl MovePlan {
    /// Pairs the visible items of `to`, top first, with the first free visible item of `from`,
    /// bottom first: by source, then by kind with equal settings except scenes and groups.
    /// `None` is black, a scene without items.
    pub fn new(
        collection: &SceneCollection,
        (from, to): (Option<SceneId>, Option<SceneId>),
        canvas: (u32, u32),
        sizes: &[SourceSize],
        settings: MoveSettings,
    ) -> Self {
        let size_of = |item: &SceneItem| match &collection.source(item.source).ok()?.kind {
            SourceKind::Scene { .. } => Some(canvas),
            SourceKind::Group { width, height, .. } => Some((*width, *height)),
            _ => sizes
                .iter()
                .find(|s| s.source == item.source)
                .map(|s| (s.width, s.height)),
        };
        let items = |id: Option<SceneId>| -> Vec<Placed> {
            id.and_then(|id| collection.composed_scene(id).ok())
                .map_or_else(Vec::new, |scene| {
                    scene
                        .items
                        .iter()
                        .filter(|i| i.visible && i.transform.pending.is_none())
                        .map(|item| (item.clone(), size_of(item)))
                        .collect()
                })
        };
        let (a, b) = (items(from), items(to));
        let partner = pair_up(collection, &a, &b);
        let mut taken = vec![None; a.len()];
        let mut pairs = Vec::new();
        let mut appearing = Vec::new();
        let mut after = Vec::new();
        for (j, item) in b.iter().enumerate() {
            if let Some(i) = partner[j] {
                taken[i] = Some(pairs.len());
                after.push(MoveLayer::Pair(pairs.len()));
                pairs.push(comparable(&a[i], item));
            } else {
                after.push(MoveLayer::Appearing(appearing.len()));
                appearing.push(item.clone());
            }
        }
        let mut disappearing = Vec::new();
        let mut before = Vec::new();
        for (i, item) in a.iter().enumerate() {
            if let Some(pair) = taken[i] {
                before.push(MoveLayer::Pair(pair));
            } else {
                before.push(MoveLayer::Disappearing(disappearing.len()));
                disappearing.push(item.clone());
            }
        }
        let (canvas_w, canvas_h) = (canvas.0 as f32, canvas.1 as f32);
        Self {
            settings,
            canvas: (canvas_w, canvas_h),
            pairs,
            appearing,
            disappearing,
            before: MoveLayer::interleave(&before, &after),
            after: MoveLayer::interleave(&after, &before),
        }
    }

    /// The items to draw, bottom to top, at progress `t` from 0 to 1.
    pub fn frame(&self, t: f32) -> Vec<MovedItem> {
        let t = t.clamp(0.0, 1.0);
        let switched = t >= self.settings.switch_fraction();
        let order = if switched { &self.after } else { &self.before };
        order
            .iter()
            .map(|layer| self.layer(*layer, t, switched))
            .collect()
    }

    fn layer(&self, layer: MoveLayer, t: f32, switched: bool) -> MovedItem {
        let center = (self.canvas.0 / 2.0, self.canvas.1 / 2.0);
        match layer {
            MoveLayer::Pair(i) => {
                let (a, b) = &self.pairs[i];
                let path = self.settings.matched;
                let base = if switched { b } else { a };
                let eased = path.easing.apply(t);
                let ends = (&a.transform, &b.transform);
                MovedItem {
                    item: SceneItem {
                        transform: between(ends, eased, path.curve, center, &base.transform),
                        ..base.clone()
                    },
                    opacity: 1.0,
                }
            }
            MoveLayer::Appearing(i) => {
                self.side(&self.appearing[i], &self.settings.appearing, t, true)
            }
            MoveLayer::Disappearing(i) => {
                self.side(&self.disappearing[i], &self.settings.disappearing, t, false)
            }
        }
    }

    /// An unmatched item travelling between its place and `side`'s position.
    fn side(&self, entry: &Placed, side: &MoveSide, t: f32, appearing: bool) -> MovedItem {
        let (item, source_size) = entry;
        let own = &item.transform;
        let away = placed(
            &zoomed(own, side.zoom_factor()),
            source_size.unwrap_or_default(),
            side.position,
            self.canvas,
        );
        let eased = side.path.easing.apply(t);
        let (ends, shown): ((&Transform, &Transform), f32) = if appearing {
            ((&away, own), eased)
        } else {
            ((own, &away), 1.0 - eased)
        };
        let center = (self.canvas.0 / 2.0, self.canvas.1 / 2.0);
        MovedItem {
            item: SceneItem {
                transform: between(ends, eased, side.path.curve, center, own),
                ..item.clone()
            },
            opacity: if side.fade {
                shown.clamp(0.0, 1.0)
            } else {
                1.0
            },
        }
    }
}

/// For each item of `b`, the index of its partner in `a`; a whole pass by source runs before the
/// pass by settings, so a same-source partner is never taken by a lookalike.
fn pair_up(collection: &SceneCollection, a: &[Placed], b: &[Placed]) -> Vec<Option<usize>> {
    let mut free = vec![true; a.len()];
    let mut partner = vec![None; b.len()];
    let kind = |item: &SceneItem| {
        collection
            .source(item.source)
            .ok()
            .map(|s| &s.kind)
            .filter(|k| !matches!(k, SourceKind::Scene { .. } | SourceKind::Group { .. }))
    };
    let matches = |by_source: bool, x: &SceneItem, y: &SceneItem| {
        if by_source {
            x.source == y.source
        } else {
            kind(x).is_some_and(|k| Some(k) == kind(y))
        }
    };
    for by_source in [true, false] {
        for j in (0..b.len()).rev() {
            if partner[j].is_some() {
                continue;
            }
            let found = (0..a.len()).find(|&i| free[i] && matches(by_source, &a[i].0, &b[j].0));
            if let Some(i) = found {
                free[i] = false;
                partner[j] = Some(i);
            }
        }
    }
    partner
}

/// The pair's items with layouts that blend into each other, once both sizes are known.
fn comparable(a: &Placed, b: &Placed) -> (SceneItem, SceneItem) {
    let (mut a_item, mut b_item) = (a.0.clone(), b.0.clone());
    if let ((_, Some(a_size)), (_, Some(b_size))) = (a, b) {
        matched(
            &mut a_item.transform,
            *a_size,
            &mut b_item.transform,
            *b_size,
        );
    }
    (a_item, b_item)
}
