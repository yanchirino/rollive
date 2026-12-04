use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use rollive_desktop::browser::{
    BRIDGE_GLOBAL, BrowserAction, BrowserSlot, MAX_PUMP_DELAY, MainThread, MessagePump,
    PAGE_METHODS, PAGE_REQUEST_PREFIX, PageCall, PageReply, PageRequest, answer_script,
    bridge_script, css_script, page_url,
};
use rollive_remote::{RemoteAction, RemoteScene, RemoteState};
use rollive_scene::{
    BrowserEvent, BrowserInput, BrowserSettings, KeyAction, KeyModifiers, PagePermission, SceneId,
};
use serde_json::json;

#[cfg(windows)]
const ABSOLUTE_PAGE: &str = r"C:\tmp\mi página.html";
#[cfg(windows)]
const ABSOLUTE_PAGE_URL: &str = "file:///C:/tmp/mi%20p%C3%A1gina.html";
#[cfg(not(windows))]
const ABSOLUTE_PAGE: &str = "/tmp/mi página.html";
#[cfg(not(windows))]
const ABSOLUTE_PAGE_URL: &str = "file:///tmp/mi%20p%C3%A1gina.html";

#[test]
fn pages_load_their_url_or_local_file_with_the_css_added() {
    let url = BrowserInput::Url {
        url: "https://example.com".into(),
    };
    assert_eq!(page_url(&url), "https://example.com");
    let file = BrowserInput::LocalFile {
        path: ABSOLUTE_PAGE.into(),
    };
    assert_eq!(page_url(&file), ABSOLUTE_PAGE_URL);
    let relative = BrowserInput::LocalFile {
        path: "pagina.html".into(),
    };
    assert_eq!(page_url(&relative), "pagina.html");
    let script = css_script("body { content: \"</style>\"; }");
    assert!(script.contains("document.createElement('style')"));
    assert!(script.contains(r#"style.textContent="body { content: \"</style>\"; }""#));
}

#[test]
fn pages_open_close_when_hidden_and_reload_when_activated() {
    let settings = BrowserSettings {
        shutdown_when_hidden: true,
        refresh_when_active: true,
        ..BrowserSettings::url("https://a")
    };
    let mut slot = BrowserSlot::new(settings.clone());
    assert_eq!(slot.sync(&settings, false, false), []);
    assert_eq!(
        slot.sync(&settings, false, true),
        [BrowserAction::Open(settings.clone())]
    );
    assert_eq!(slot.sync(&settings, true, true), [BrowserAction::Reload]);
    assert_eq!(slot.sync(&settings, true, true), []);
    assert_eq!(slot.sync(&settings, false, false), [BrowserAction::Close]);
    assert!(!slot.is_open());
    slot.sync(&settings, false, true);
    let moved = BrowserSettings {
        width: 1280,
        ..settings
    };
    assert_eq!(
        slot.sync(&moved, false, true),
        [BrowserAction::Close, BrowserAction::Open(moved.clone())]
    );
    assert_eq!(slot.settings(), &moved);
    let always = BrowserSettings::url("https://b");
    let mut open = BrowserSlot::new(always.clone());
    assert_eq!(
        open.sync(&always, false, false),
        [BrowserAction::Open(always.clone())]
    );
    assert_eq!(open.sync(&always, true, false), []);
}

#[test]
fn page_input_events_are_typed_on_the_wire() {
    let key = BrowserEvent::Key {
        action: KeyAction::Char,
        key_code: 65,
        text: "a".into(),
        modifiers: KeyModifiers {
            shift: true,
            ..KeyModifiers::default()
        },
    };
    let json = serde_json::to_value(&key).unwrap();
    assert_eq!(json["type"], "key");
    assert_eq!(json["action"], "char");
    assert_eq!(json["keyCode"], 65);
    assert_eq!(json["modifiers"]["shift"], true);
    let wheel: BrowserEvent = serde_json::from_value(serde_json::json!({
        "type": "mouseWheel", "x": 0, "y": 0, "deltaX": 0, "deltaY": -120,
        "modifiers": {"shift": false, "control": false, "alt": false, "meta": false}
    }))
    .unwrap();
    assert!(matches!(
        wheel,
        BrowserEvent::MouseWheel { delta_y: -120, .. }
    ));
}

#[test]
fn the_page_bridge_offers_only_the_calls_its_level_unlocks() {
    let none = bridge_script(PagePermission::None);
    assert!(none.contains(&format!("window.{BRIDGE_GLOBAL}=studio")));
    assert!(none.contains("const level=0;"));
    assert!(
        !PAGE_METHODS
            .iter()
            .any(|(name, ..)| none.contains(&format!("\"{name}\"")))
    );
    let user = bridge_script(PagePermission::ReadUser);
    assert!(user.contains("const level=2;"));
    assert!(user.contains(r#"["getScenes",null]"#));
    assert!(!user.contains("setCurrentScene"));
    let full = bridge_script(PagePermission::Full);
    assert!(full.contains(r#"["setCurrentScene","name"]"#));
    assert!(full.contains(r#"["stopStreaming",null]"#));
    for (name, arg, call) in PAGE_METHODS {
        let mut request = json!({ "id": 7, "call": name });
        if let Some(arg) = arg {
            request[arg] = json!("Escena");
        }
        let line = format!("{PAGE_REQUEST_PREFIX}{request}");
        let parsed = PageRequest::parse(&line).unwrap();
        assert_eq!(parsed.id, 7);
        assert_eq!(parsed.call.required(), call.required());
    }
    assert_eq!(
        PageRequest::parse("{\"id\":1,\"call\":\"getStatus\"}"),
        None
    );
    assert_eq!(
        PageRequest::parse(&format!("{PAGE_REQUEST_PREFIX}{{}}")),
        None
    );
    assert_eq!(
        answer_script(3, &json!(["A"])),
        format!("window.{BRIDGE_GLOBAL}&&window.{BRIDGE_GLOBAL}.__answer(3,[\"A\"]);")
    );
}

#[test]
fn page_calls_answer_from_the_studio_or_act_on_it() {
    let scene = SceneId::new();
    let state = RemoteState {
        scenes: vec![RemoteScene {
            id: scene,
            name: "Escena".into(),
        }],
        program: Some(scene),
        recording: true,
        ..RemoteState::default()
    };
    let reply = |call| PageReply::to(&call, &state);
    assert_eq!(
        reply(PageCall::GetStatus),
        PageReply::Answer(json!({"recording": true, "streaming": false}))
    );
    assert_eq!(
        reply(PageCall::GetCurrentScene),
        PageReply::Answer(json!({"name": "Escena"}))
    );
    assert_eq!(
        reply(PageCall::GetScenes),
        PageReply::Answer(json!(["Escena"]))
    );
    assert_eq!(
        reply(PageCall::SetCurrentScene {
            name: "Escena".into()
        }),
        PageReply::Act(RemoteAction::SetProgram { scene })
    );
    assert_eq!(
        reply(PageCall::SetCurrentScene {
            name: "Otra".into()
        }),
        PageReply::Answer(json!(false))
    );
    let actions = [
        (PageCall::StartRecording, RemoteAction::StartRecording),
        (PageCall::StopRecording, RemoteAction::StopRecording),
        (PageCall::StartStreaming, RemoteAction::StartStreaming),
        (PageCall::StopStreaming, RemoteAction::StopStreaming),
    ];
    for (call, action) in actions {
        assert_eq!(reply(call), PageReply::Act(action));
    }
    let empty = RemoteState::default();
    assert_eq!(
        PageReply::to(&PageCall::GetCurrentScene, &empty),
        PageReply::Answer(serde_json::Value::Null)
    );
}

/// Builds without the engine: pages never paint. Builds with it start the engine on the main
/// thread, which libtest never offers, so `browser_live` covers them instead.
#[cfg(not(feature = "browser"))]
mod without_engine {
    use std::sync::Arc;

    use rollive_desktop::browser::BrowserHub;
    use rollive_desktop::media::MediaFrame;
    use rollive_scene::{BrowserEvent, BrowserSettings, KeyModifiers, MouseButton, SourceKind};
    use rollive_setup::{Setup, SetupKind};

    fn inline() -> BrowserHub {
        BrowserHub::new(Arc::new(|job| job()), std::env::temp_dir())
    }

    #[test]
    fn without_the_page_engine_sources_report_it_and_stay_empty() {
        assert!(!BrowserHub::available());
        let hub = inline();
        let mut setup = Setup::new("A", SetupKind::Stream, "Escena");
        let settings = BrowserSettings {
            shutdown_when_hidden: true,
            reroute_audio: true,
            ..BrowserSettings::url("https://a")
        };
        let id = setup
            .scenes
            .add_source(setup.scenes.program, "Web", SourceKind::Browser(settings))
            .unwrap();
        hub.start();
        hub.sync(&setup.scenes, 30.0);
        assert_eq!(hub.frames(), []);
        assert_eq!(hub.requests().len(), 0);
        hub.answer(id, 1, &serde_json::Value::Null);
        assert_eq!(hub.audio().len(), 0);
        let click = BrowserEvent::MouseButton {
            x: 1,
            y: 2,
            button: MouseButton::Left,
            up: false,
            clicks: 1,
            modifiers: KeyModifiers::default(),
        };
        assert!(hub.interact(id, &click));
        assert!(hub.refresh(id));
        let other = setup.scenes.add_scene("Otra");
        setup.scenes.set_program(other).unwrap();
        hub.sync(&setup.scenes, 30.0);
        assert_eq!(hub.frames(), [(id, MediaFrame::Clear)]);
        assert!(!hub.refresh(id));
        assert!(!hub.interact(id, &click));
        setup.scenes.remove_source(id).unwrap();
        hub.sync(&setup.scenes, 30.0);
        assert!(!hub.refresh(id));
        let open = setup
            .scenes
            .add_source(
                other,
                "Web 2",
                SourceKind::Browser(BrowserSettings::url("https://b")),
            )
            .unwrap();
        hub.sync(&setup.scenes, 30.0);
        setup.scenes.remove_source(open).unwrap();
        hub.sync(&setup.scenes, 30.0);
        assert!(format!("{hub:?}").contains("BrowserHub"));
    }
}

static ASKED: AtomicUsize = AtomicUsize::new(0);
static IDLE: AtomicUsize = AtomicUsize::new(0);

fn ask() {
    ASKED.fetch_add(1, Ordering::SeqCst);
}

fn idle() {
    IDLE.fetch_add(1, Ordering::SeqCst);
}

fn inline_main_thread() -> MainThread {
    Arc::new(|job| job())
}

fn wait_for(passes: &AtomicUsize, at_least: usize) {
    let start = Instant::now();
    while passes.load(Ordering::SeqCst) < at_least {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "the pump never ran"
        );
        std::thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn the_pump_runs_a_pass_when_asked() {
    let pump = MessagePump::new(inline_main_thread(), ask);
    pump.schedule(Duration::ZERO);
    wait_for(&ASKED, 1);
    pump.clone().schedule(Duration::ZERO);
    wait_for(&ASKED, 2);
    assert!(format!("{pump:?}").contains("MessagePump"));
}

#[test]
fn a_far_request_never_delays_the_idle_pass() {
    let pump = MessagePump::new(inline_main_thread(), idle);
    pump.schedule(MAX_PUMP_DELAY * 1000);
    wait_for(&IDLE, 2);
}
