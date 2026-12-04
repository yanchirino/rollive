use rollive_guest::Room;
use rollive_scene::{SceneCollection, SourceId, SourceKind};
use uuid::Uuid;

/// Remote-guest sources whose slot holds an admitted guest, with that guest's id.
pub fn guest_sources(scenes: &SceneCollection, room: &Room) -> Vec<(SourceId, Uuid)> {
    scenes
        .sources
        .iter()
        .filter_map(|source| match source.kind {
            SourceKind::RemoteGuest { slot, .. } => room.in_slot(slot).map(|g| (source.id, g.id)),
            _ => None,
        })
        .collect()
}
