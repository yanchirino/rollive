use std::time::Duration;

use rollive_render::ItemFades;
use rollive_scene::{ItemTransition, SceneCollection, SourceKind, TransitionKind};

fn ms(value: u64) -> Duration {
    Duration::from_millis(value)
}

fn close(a: Option<f32>, b: f32) -> bool {
    a.is_some_and(|a| (a - b).abs() < 1e-3)
}

#[test]
fn fades_play_when_visibility_changes_and_cuts_are_immediate() {
    let mut c = SceneCollection::new("A");
    let s = c.program;
    c.add_source(s, "a", SourceKind::color()).unwrap();
    c.add_source(s, "b", SourceKind::color()).unwrap();
    let [faded, cut] = [0, 1].map(|i| c.scene(s).unwrap().items[i].id);
    let fade = Some(ItemTransition {
        kind: TransitionKind::Fade,
        duration_ms: 500,
    });
    let stinger = Some(ItemTransition {
        kind: TransitionKind::Stinger(rollive_scene::StingerSettings::default()),
        duration_ms: 500,
    });
    c.edit_item(s, faded, |i| {
        i.show_transition.clone_from(&fade);
        i.hide_transition = fade;
    })
    .unwrap();
    c.edit_item(s, cut, |i| i.hide_transition = stinger)
        .unwrap();
    let mut played = ItemFades::default();
    played.update(&c, ms(0));
    let item = |c: &SceneCollection, id| c.item(s, id).unwrap().clone();
    assert!(close(played.opacity(&item(&c, faded)), 1.0));
    c.edit_item(s, faded, |i| i.visible = false).unwrap();
    c.edit_item(s, cut, |i| i.visible = false).unwrap();
    played.update(&c, ms(1000));
    assert!(close(played.opacity(&item(&c, faded)), 1.0));
    assert_eq!(played.opacity(&item(&c, cut)), None);
    played.update(&c, ms(1250));
    assert!(close(played.opacity(&item(&c, faded)), 0.5));
    played.update(&c, ms(1500));
    assert_eq!(played.opacity(&item(&c, faded)), None);
    c.edit_item(s, faded, |i| i.visible = true).unwrap();
    played.update(&c, ms(2000));
    played.update(&c, ms(2100));
    assert!(close(played.opacity(&item(&c, faded)), 0.2));
    c.remove_item(s, cut).unwrap();
    played.update(&c, ms(2200));
    assert!(close(played.opacity(&item(&c, faded)), 0.4));
}

#[test]
fn untracked_items_show_as_they_are() {
    let mut c = SceneCollection::new("A");
    let s = c.program;
    c.add_source(s, "a", SourceKind::color()).unwrap();
    let mut item = c.scene(s).unwrap().items[0].clone();
    let fades = ItemFades::default();
    assert_eq!(fades.opacity(&item), Some(1.0));
    item.visible = false;
    assert_eq!(fades.opacity(&item), None);
}

#[test]
fn the_program_snapshot_is_what_fades() {
    let mut c = SceneCollection::new("A");
    let s = c.program;
    c.add_source(s, "a", SourceKind::color()).unwrap();
    c.snapshot_program(false).unwrap();
    let id = c.scene(s).unwrap().items[0].id;
    c.edit_item(s, id, |i| i.visible = false).unwrap();
    let mut fades = ItemFades::default();
    fades.update(&c, ms(0));
    let snapshot_item = c.program_snapshot.as_ref().unwrap().items[0].clone();
    assert_eq!(fades.opacity(&snapshot_item), Some(1.0));
}
