use std::time::Duration;

use rollive_render::FieldClock;

fn ms(value: u64) -> Duration {
    Duration::from_millis(value)
}

#[test]
fn the_second_field_shows_halfway_to_the_next_frame() {
    let mut clock = FieldClock::default();
    assert!(!clock.second_field(ms(0)));
    clock.frame(ms(0));
    assert!(!clock.second_field(ms(30)));
    clock.frame(ms(40));
    assert!(!clock.second_field(ms(50)));
    assert!(clock.second_field(ms(59)));
    assert!(clock.second_field(ms(60)));
    clock.frame(ms(80));
    assert!(!clock.second_field(ms(85)));
    assert!(clock.second_field(ms(100)));
}
