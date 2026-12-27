use serde::{Deserialize, Serialize};

use crate::blend_method::BlendMethod;
use crate::blend_mode::BlendMode;
use crate::deinterlace::Deinterlace;
use crate::extension_config::ExtensionConfig;
use crate::filter::Filter;
use crate::filter_id::FilterId;
use crate::filter_preset::FilterPreset;
use crate::filter_type::FilterType;
use crate::item_transform::ItemTransform;
use crate::item_transition::ItemTransition;
use crate::placed_item::PlacedItem;
use crate::scale_filter::ScaleFilter;
use crate::scene_id::SceneId;
use crate::scene_item_id::SceneItemId;
use crate::scene_transition::SceneTransition;
use crate::source_id::SourceId;
use crate::source_kind::SourceKind;
use crate::source_size::SourceSize;
use crate::transform::Transform;

/// Every edit the UI can make to a scene collection.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum SceneCommand {
    /// `items` are drawn bottom to top, as in `Scene::items`.
    AddScene {
        name: String,
        items: Vec<PlacedItem>,
    },
    RenameScene {
        scene: SceneId,
        name: String,
    },
    RemoveScene {
        scene: SceneId,
    },
    MoveScene {
        from: usize,
        to: usize,
    },
    /// Adds the vertical canvas with one scene per main scene; `width` and `height` are the main
    /// canvas's.
    CreateVertical {
        width: u32,
        height: u32,
        sizes: Vec<SourceSize>,
    },
    RemoveVertical,
    AddVerticalScene {
        name: String,
    },
    LinkVertical {
        linked: bool,
    },
    /// `None` switches to the scene with the current transition again.
    SetSceneTransition {
        scene: SceneId,
        transition: Option<SceneTransition>,
    },
    SetProgram {
        scene: SceneId,
    },
    SetPreview {
        scene: Option<SceneId>,
    },
    /// Studio-mode take of `scene` to program; ignored while a transition is running.
    Take {
        scene: SceneId,
    },
    AddSource {
        scene: SceneId,
        name: String,
        kind: SourceKind,
    },
    /// Places the existing source itself in `scene`; edits to it show everywhere it is used.
    AddReference {
        scene: SceneId,
        source: SourceId,
    },
    /// Places an independent copy of `item`'s source, with the item's transform, in `into`.
    Duplicate {
        scene: SceneId,
        item: SceneItemId,
        into: SceneId,
    },
    RenameSource {
        source: SourceId,
        name: String,
    },
    UpdateSource {
        source: SourceId,
        kind: SourceKind,
    },
    RemoveSource {
        source: SourceId,
    },
    SetDeinterlace {
        source: SourceId,
        deinterlace: Deinterlace,
    },
    RemoveItem {
        scene: SceneId,
        item: SceneItemId,
    },
    /// Moves the item to index `to` of its scene's bottom-to-top list.
    MoveItem {
        scene: SceneId,
        item: SceneItemId,
        to: usize,
    },
    SetVisible {
        scene: SceneId,
        item: SceneItemId,
        visible: bool,
    },
    SetLocked {
        scene: SceneId,
        item: SceneItemId,
        locked: bool,
    },
    SetTransform {
        scene: SceneId,
        item: SceneItemId,
        transform: Transform,
    },
    /// Several items' transforms as one edit, for gestures on a multiple selection.
    SetTransforms {
        scene: SceneId,
        items: Vec<ItemTransform>,
    },
    SetScaleFilter {
        scene: SceneId,
        item: SceneItemId,
        filter: ScaleFilter,
    },
    SetBlendMode {
        scene: SceneId,
        item: SceneItemId,
        mode: BlendMode,
    },
    SetBlendMethod {
        scene: SceneId,
        item: SceneItemId,
        method: BlendMethod,
    },
    SetShowTransition {
        scene: SceneId,
        item: SceneItemId,
        transition: Option<ItemTransition>,
    },
    SetHideTransition {
        scene: SceneId,
        item: SceneItemId,
        transition: Option<ItemTransition>,
    },
    /// `sizes` measures items without a box, so the group's box can fit them.
    GroupItems {
        scene: SceneId,
        items: Vec<SceneItemId>,
        name: String,
        sizes: Vec<SourceSize>,
    },
    Ungroup {
        scene: SceneId,
        item: SceneItemId,
    },
    /// Fits the group shown by `scene` to its items after one of them changed.
    ResizeGroup {
        scene: SceneId,
        sizes: Vec<SourceSize>,
    },
    /// Converts items saved in an older layout once their sources' sizes are known.
    ResolveLegacy {
        sizes: Vec<SourceSize>,
    },
    AddFilter {
        source: SourceId,
        filter: FilterType,
    },
    AddExtensionFilter {
        source: SourceId,
        config: ExtensionConfig,
    },
    /// Replaces the source's audio filters with the preset's chain; repeating it changes nothing.
    ApplyPreset {
        source: SourceId,
        preset: FilterPreset,
    },
    UpdateFilter {
        source: SourceId,
        filter: Filter,
    },
    RemoveFilter {
        source: SourceId,
        filter: FilterId,
    },
    MoveFilter {
        source: SourceId,
        from: usize,
        to: usize,
    },
}

impl SceneCommand {
    /// Switching scenes is live production, not an edit: undo must never change what is on air.
    /// Converting old layouts changes nothing visible, so there is nothing to undo either.
    pub fn records_history(&self) -> bool {
        !matches!(
            self,
            Self::SetProgram { .. }
                | Self::LinkVertical { .. }
                | Self::SetPreview { .. }
                | Self::Take { .. }
                | Self::ResolveLegacy { .. }
        )
    }
}
