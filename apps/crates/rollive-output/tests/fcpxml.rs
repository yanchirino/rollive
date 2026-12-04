use std::path::PathBuf;

use rollive_output::{FcpProject, Marker, fcpxml};
use rollive_setup::FrameRate;

fn marker(at_ms: i64, title: &str) -> Marker {
    Marker {
        at_ms,
        title: title.into(),
    }
}

#[test]
fn builds_cut_spine_with_iso_lanes_and_markers() {
    let project = FcpProject {
        name: "Podcast & co".into(),
        rate: FrameRate::new(30, 1),
        width: 1920,
        height: 1080,
        duration_ms: 10_000,
        program: PathBuf::from("/r/s/Programa.mp4"),
        isos: vec![("Cámara".into(), PathBuf::from("/r/s/Cámara 1.mp4"))],
        cuts: vec![
            marker(0, "Intro"),
            marker(4_000, "Charla"),
            marker(20_000, "fuera"),
        ],
        markers: vec![marker(5_000, "Pregunta")],
    };
    let xml = fcpxml(&project);
    assert!(xml.starts_with("<?xml"));
    assert!(xml.contains("<event name=\"Podcast &amp; co\">"));
    assert!(xml.contains("frameDuration=\"1/30s\" width=\"1920\" height=\"1080\""));
    assert!(xml.contains("src=\"file:///r/s/Cámara%201.mp4\""));
    assert!(
        xml.contains("name=\"Intro\" offset=\"0/1000s\" start=\"0/1000s\" duration=\"4000/1000s\"")
    );
    assert!(xml.contains(
        "name=\"Charla\" offset=\"4000/1000s\" start=\"4000/1000s\" duration=\"6000/1000s\""
    ));
    assert!(xml.contains("ref=\"a1\" lane=\"1\""));
    assert!(xml.contains("<marker start=\"5000/1000s\" duration=\"1/30s\" value=\"Pregunta\"/>"));
    assert!(!xml.contains("fuera"));
    assert_eq!(xml.matches("<asset-clip ref=\"a0\"").count(), 2);
}

#[test]
fn without_cuts_the_program_is_one_clip() {
    let project = FcpProject {
        name: "x".into(),
        rate: FrameRate::new(60_000, 1001),
        width: 1280,
        height: 720,
        duration_ms: 1_000,
        program: PathBuf::from("/p.mp4"),
        isos: vec![],
        cuts: vec![],
        markers: vec![],
    };
    let xml = fcpxml(&project);
    assert_eq!(xml.matches("<asset-clip").count(), 1);
    assert!(xml.contains("name=\"Programa\""));
    assert!(xml.contains("frameDuration=\"1001/60000s\""));
}
