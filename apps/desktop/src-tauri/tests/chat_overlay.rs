use std::time::{Duration, Instant};

use rollive_chat::{Badge, BadgeRole, ChatKind, ChatMessage, ChatPart, ChatUpdate};
use rollive_desktop::browser::{PAGE_REQUEST_PREFIX, PageCall, PageReply};
use rollive_desktop::chat_overlay::{
    FeaturedQueue, FeaturedState, OVERLAY_FUNCTION, OverlayTimer, OverlayView, chat_lines,
    message_html, overlay_browser, overlay_page, view_script, write_overlay_page,
};
use rollive_remote::RemoteState;
use rollive_scene::{
    BrowserInput, ChatOverlaySettings, FeaturedSettings, OverlayStyle, PagePermission, SourceKind,
};
use rollive_setup::Platform;

const TEN_S: Option<Duration> = Some(Duration::from_secs(10));

fn message(id: &str, author: &str, text: &str) -> ChatMessage {
    ChatMessage {
        id: id.into(),
        platform: Platform::Twitch,
        author: author.into(),
        author_id: format!("{author}-id"),
        parts: vec![ChatPart::text(text)],
        color: None,
        badges: Vec::new(),
        amount: None,
        kind: ChatKind::Message,
    }
}

fn current(queue: &FeaturedQueue, now: Instant) -> Option<String> {
    queue.state(now, TEN_S).current.map(|m| m.id)
}

#[test]
fn featured_messages_show_in_turn_for_their_time() {
    let start = Instant::now();
    let mut queue = FeaturedQueue::default();
    assert!(queue.feature(message("1", "ana", "hola"), start));
    assert!(queue.feature(message("2", "luis", "qué tal"), start));
    assert!(!queue.feature(message("2", "luis", "qué tal"), start));
    assert_eq!(current(&queue, start).as_deref(), Some("1"));
    assert_eq!(queue.state(start, TEN_S).waiting.len(), 1);

    let later = start + Duration::from_secs(4);
    assert!(!queue.tick(later, TEN_S));
    assert_eq!(queue.state(later, TEN_S).remaining_ms, Some(6000));

    let after = start + Duration::from_secs(10);
    assert!(queue.tick(after, TEN_S));
    assert_eq!(current(&queue, after).as_deref(), Some("2"));
    assert!(!queue.tick(after + Duration::from_secs(60), None));
    assert_eq!(queue.state(after, None).remaining_ms, None);
}

#[test]
fn featured_messages_leave_by_hand() {
    let now = Instant::now();
    let mut queue = FeaturedQueue::default();
    for (id, author) in [("1", "ana"), ("2", "luis"), ("3", "eva")] {
        queue.feature(message(id, author, "hola"), now);
    }
    assert!(queue.withdraw(Platform::Twitch, "2", now));
    assert_eq!(current(&queue, now).as_deref(), Some("1"));
    assert!(queue.withdraw(Platform::Twitch, "1", now));
    assert_eq!(current(&queue, now).as_deref(), Some("3"));
    assert!(!queue.withdraw(Platform::Kick, "3", now));
    assert!(queue.skip(now));
    assert_eq!(current(&queue, now), None);
    assert!(!queue.skip(now));

    queue.feature(message("4", "ana", "hola"), now);
    queue.feature(message("5", "ana", "hola"), now);
    assert!(queue.clear());
    assert_eq!(
        queue.state(now, TEN_S),
        FeaturedState {
            current: None,
            waiting: Vec::new(),
            remaining_ms: None,
        }
    );
    assert!(!queue.clear());
}

#[test]
fn moderation_takes_messages_out_of_the_queue() {
    let now = Instant::now();
    let mut queue = FeaturedQueue::default();
    for (id, author) in [("1", "ana"), ("2", "luis"), ("3", "ana")] {
        queue.feature(message(id, author, "hola"), now);
    }
    let deleted = ChatUpdate::Deleted {
        platform: Platform::Twitch,
        id: "1".into(),
    };
    assert!(queue.apply(&deleted, now));
    assert_eq!(current(&queue, now).as_deref(), Some("2"));
    let banned = ChatUpdate::Cleared {
        platform: Platform::Twitch,
        author: "ana".into(),
    };
    assert!(queue.apply(&banned, now));
    assert_eq!(queue.state(now, TEN_S).waiting, Vec::new());
    assert!(!queue.apply(&ChatUpdate::Message(message("9", "x", "y")), now));
}

#[test]
fn chat_sources_show_only_the_audience() {
    let mut own = message("own", "me", "gracias");
    own.badges.push(Badge {
        role: BadgeRole::Owner,
        label: "Broadcaster".into(),
        image: None,
    });
    let mut paid = message("paid", "rich", "toma");
    paid.amount = Some("5 €".into());
    let mut event = message("sub", "fan", "se suscribió");
    event.kind = ChatKind::Event;
    let mut kick = message("k", "kicker", "hola");
    kick.platform = Platform::Kick;
    let messages = vec![
        message("1", "ana", "hola"),
        own,
        paid,
        event,
        message("cmd", "bot", "  !discord"),
        kick,
        message("2", "luis", "buen stream"),
        message("3", "eva", "qué micro"),
    ];
    let settings = ChatOverlaySettings {
        platforms: vec![Platform::Twitch],
        max_lines: 2,
        ..ChatOverlaySettings::default()
    };
    let ids: Vec<&str> = chat_lines(&messages, &settings)
        .iter()
        .map(|m| m.id.as_str())
        .collect();
    assert_eq!(ids, ["2", "3"]);
}

#[test]
fn messages_render_escaped_with_their_emotes() {
    let mut line = message("1", "<b>ana</b>", "hola ");
    line.parts.push(ChatPart::Emote {
        name: "Kappa".into(),
        url: Some("https://e/kappa.png?a=1&b=\"2\"".into()),
    });
    line.parts.push(ChatPart::Emote {
        name: "<3".into(),
        url: None,
    });
    line.color = Some("#ff8800".into());
    line.badges.push(Badge {
        role: BadgeRole::Moderator,
        label: "Mod".into(),
        image: Some("https://b/mod.png".into()),
    });
    let html = message_html(&line);
    assert!(html.contains("&lt;b&gt;ana&lt;/b&gt;"));
    assert!(html.contains(r#"src="https://e/kappa.png?a=1&amp;b=&quot;2&quot;" alt="Kappa""#));
    assert!(html.contains("&lt;3"));
    assert!(html.contains(r#"style="color:#ff8800""#));
    assert!(html.contains(r#"<img class="badge" src="https://b/mod.png""#));
    assert!(html.contains("viewBox=\"0 0 17.14 20\""));

    line.color = Some("red;background:url(x)".into());
    line.platform = Platform::Custom;
    let html = message_html(&line);
    assert!(!html.contains("style="));
    assert!(!html.contains("<svg"));
    for platform in [Platform::Youtube, Platform::Kick] {
        line.platform = platform;
        assert!(message_html(&line).contains("<svg"));
    }
}

#[test]
fn views_carry_style_lines_and_timer() {
    let messages = vec![message("1", "ana", "hola")];
    let chat = OverlayView::chat(&ChatOverlaySettings::default(), &messages);
    assert_eq!(chat.style, OverlayStyle::Panel);
    assert!(!chat.featured);
    assert_eq!(chat.color, "rgba(11,13,16,0.380)");
    assert_eq!(chat.fade_s, 0);
    assert_eq!(chat.lines[0].key, "twitch:1");

    let state = FeaturedState {
        current: Some(message("2", "eva", "qué micro")),
        waiting: Vec::new(),
        remaining_ms: Some(4000),
    };
    let featured = OverlayView::featured(&FeaturedSettings::default(), &state, Some(10_000));
    assert!(featured.featured);
    assert_eq!(featured.style, OverlayStyle::Banner);
    assert_eq!(featured.size, 18.0);
    assert_eq!(
        featured.timer,
        Some(OverlayTimer {
            remaining_ms: 4000,
            total_ms: 10_000,
        })
    );
    let held = FeaturedState {
        remaining_ms: None,
        ..state
    };
    assert_eq!(
        OverlayView::featured(&FeaturedSettings::default(), &held, None).timer,
        None
    );

    let script = view_script(&featured);
    assert!(script.starts_with(&format!("window.{OVERLAY_FUNCTION}&&")));
    assert!(script.contains("\"remainingMs\":4000"));
}

#[test]
fn chat_sources_open_the_internal_page_without_controls() {
    let dir = tempfile::tempdir().unwrap();
    let page = write_overlay_page(dir.path()).unwrap();
    let written = std::fs::read_to_string(&page).unwrap();
    assert_eq!(written, overlay_page());
    let ready = serde_json::Value::from(format!(
        "{PAGE_REQUEST_PREFIX}{{\"call\":\"{}\",\"id\":0}}",
        PageCall::OVERLAY_READY
    ));
    assert!(written.contains(&format!("console.log({ready})")));

    let chat = SourceKind::Chat(ChatOverlaySettings {
        width: 300,
        height: 500,
        ..ChatOverlaySettings::default()
    });
    let settings = overlay_browser(&chat, &page).unwrap();
    assert_eq!((settings.width, settings.height), (300, 500));
    assert_eq!(settings.page_permissions, PagePermission::None);
    assert_eq!(
        settings.input,
        BrowserInput::LocalFile {
            path: page.to_string_lossy().into_owned()
        }
    );
    let restyled = SourceKind::Chat(ChatOverlaySettings {
        width: 300,
        height: 500,
        style: OverlayStyle::Minimal,
        ..ChatOverlaySettings::default()
    });
    assert_eq!(overlay_browser(&restyled, &page), Some(settings));
    let featured = SourceKind::FeaturedMessage(FeaturedSettings::default());
    assert_eq!(overlay_browser(&featured, &page).unwrap().height, 160);
    assert_eq!(overlay_browser(&SourceKind::color(), &page), None);

    assert_eq!(PageCall::OverlayReady.required(), PagePermission::None);
    assert_eq!(
        PageReply::to(&PageCall::OverlayReady, &RemoteState::default()),
        PageReply::Answer(serde_json::Value::Null)
    );
}
