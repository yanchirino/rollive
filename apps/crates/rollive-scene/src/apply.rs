use crate::collection::SceneCollection;
use crate::error::Result;
use crate::filter_kind::FilterKind;
use crate::scene_command::SceneCommand;

impl SceneCollection {
    /// Applies one UI edit.
    #[allow(clippy::too_many_lines, reason = "one arm per UI edit")]
    pub fn apply(&mut self, command: SceneCommand) -> Result<()> {
        match command {
            SceneCommand::AddScene { name, items } => self.add_scene_with(&name, &items),
            SceneCommand::RenameScene { scene, name } => self.rename_scene(scene, &name),
            SceneCommand::RemoveScene { scene } => self.remove_scene(scene),
            SceneCommand::MoveScene { from, to } => self.move_scene(from, to),
            SceneCommand::CreateVertical {
                width,
                height,
                sizes,
            } => self.create_vertical((width, height), &sizes),
            SceneCommand::RemoveVertical => {
                self.remove_vertical();
                Ok(())
            }
            SceneCommand::AddVerticalScene { name } => self.add_vertical_scene(&name).map(|_| ()),
            SceneCommand::LinkVertical { linked } => self.link_vertical(linked),
            SceneCommand::SetSceneTransition { scene, transition } => {
                self.scene_mut(scene)?.transition = transition;
                Ok(())
            }
            SceneCommand::SetProgram { scene } => self.set_program(scene),
            SceneCommand::Take { scene } => self.put_on_air(self.programs_taking(scene)?),
            SceneCommand::SetPreview { scene } => self.set_preview(scene),
            SceneCommand::AddSource { scene, name, kind } => {
                self.add_source(scene, &name, kind).map(|_| ())
            }
            SceneCommand::AddReference { scene, source } => {
                self.add_reference(scene, source).map(|_| ())
            }
            SceneCommand::Duplicate { scene, item, into } => {
                self.duplicate(scene, item, into).map(|_| ())
            }
            SceneCommand::RenameSource { source, name } => self.rename_source(source, &name),
            SceneCommand::UpdateSource { source, kind } => self.update_source(source, kind),
            SceneCommand::RemoveSource { source } => self.remove_source(source),
            SceneCommand::SetDeinterlace {
                source,
                deinterlace,
            } => {
                self.source_mut(source)?.deinterlace = deinterlace;
                Ok(())
            }
            SceneCommand::RemoveItem { scene, item } => self.remove_item(scene, item),
            SceneCommand::MoveItem { scene, item, to } => self.move_item(scene, item, to),
            SceneCommand::SetVisible {
                scene,
                item,
                visible,
            } => self.edit_item(scene, item, |i| i.visible = visible),
            SceneCommand::SetLocked {
                scene,
                item,
                locked,
            } => self.edit_item(scene, item, |i| i.locked = locked),
            SceneCommand::SetTransform {
                scene,
                item,
                transform,
            } => self.set_transform(scene, item, transform),
            SceneCommand::SetTransforms { scene, items } => {
                let pairs: Vec<_> = items.iter().map(|i| (i.item, i.transform)).collect();
                self.set_transforms(scene, &pairs)
            }
            SceneCommand::SetScaleFilter {
                scene,
                item,
                filter,
            } => self.edit_item(scene, item, |i| i.scale_filter = filter),
            SceneCommand::SetBlendMode { scene, item, mode } => {
                self.edit_item(scene, item, |i| i.blend_mode = mode)
            }
            SceneCommand::SetBlendMethod {
                scene,
                item,
                method,
            } => self.edit_item(scene, item, |i| i.blend_method = method),
            SceneCommand::SetShowTransition {
                scene,
                item,
                transition,
            } => self.edit_item(scene, item, |i| i.show_transition = transition),
            SceneCommand::SetHideTransition {
                scene,
                item,
                transition,
            } => self.edit_item(scene, item, |i| i.hide_transition = transition),
            SceneCommand::GroupItems {
                scene,
                items,
                name,
                sizes,
            } => self.group_items(scene, &items, &name, &sizes).map(|_| ()),
            SceneCommand::Ungroup { scene, item } => self.ungroup(scene, item),
            SceneCommand::ResizeGroup { scene, sizes } => self.resize_group(scene, &sizes),
            SceneCommand::ResolveLegacy { sizes } => {
                self.resolve_legacy(&sizes);
                Ok(())
            }
            SceneCommand::AddFilter { source, filter } => {
                self.add_filter(source, filter).map(|_| ())
            }
            SceneCommand::AddExtensionFilter { source, config } => self
                .push_filter(source, FilterKind::Extension(config))
                .map(|_| ()),
            SceneCommand::ApplyPreset { source, preset } => self.apply_preset(source, preset),
            SceneCommand::UpdateFilter { source, filter } => self.update_filter(source, filter),
            SceneCommand::RemoveFilter { source, filter } => self.remove_filter(source, filter),
            SceneCommand::MoveFilter { source, from, to } => self.move_filter(source, from, to),
        }
    }
}
