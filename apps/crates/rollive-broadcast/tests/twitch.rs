mod support;

use rollive_broadcast::{Api, BroadcastError};
use rollive_setup::{Platform, PlatformCategory, Privacy, YoutubeOptions};
use support::{OK, http_server};

const USER: &str = r#"{"data":[{"id":"7","login":"janedoe","display_name":"Jane Doe"}]}"#;

#[test]
fn account_reads_the_user_and_its_stream_key() {
    let (base, server) = http_server(vec![
        (OK, USER),
        (OK, r#"{"data":[{"stream_key":"live_7"}]}"#),
    ]);
    let account = Api::at(Platform::Twitch, &base, "cid", "tok")
        .account()
        .unwrap();
    assert_eq!(
        (
            account.name.as_str(),
            account.channel.as_str(),
            account.key.as_str()
        ),
        ("Jane Doe", "janedoe", "live_7")
    );
    let seen = server.join().unwrap();
    assert_eq!(seen[1].0, "GET /streams/key?broadcaster_id=7");
}

#[test]
fn categories_and_update() {
    let (base, server) = http_server(vec![
        (OK, r#"{"data":[{"id":"509658","name":"Just Chatting"}]}"#),
        (OK, USER),
        (204, ""),
    ]);
    let api = Api::at(Platform::Twitch, &base, "cid", "tok");
    assert_eq!(
        api.categories("just").unwrap(),
        [PlatformCategory {
            platform: Platform::Twitch,
            id: "509658".into(),
            name: "Just Chatting".into(),
        }]
    );
    assert_eq!(
        api.start(
            "Hola",
            Some("509658"),
            Privacy::Public,
            &YoutubeOptions::default()
        )
        .unwrap(),
        None
    );
    let seen = server.join().unwrap();
    assert_eq!(seen[0].0, "GET /search/categories?query=just");
    assert_eq!(seen[2].0, "PATCH /channels?broadcaster_id=7");
    assert_eq!(seen[2].1, r#"{"game_id":"509658","title":"Hola"}"#);
}

#[test]
fn an_expired_token_is_told_apart() {
    let (base, _server) = http_server(vec![(401, "{}")]);
    let error = Api::at(Platform::Twitch, &base, "cid", "tok")
        .account()
        .unwrap_err();
    assert!(matches!(error, BroadcastError::Unauthorized));
    assert!(matches!(
        Api::new(Platform::Custom, "", ""),
        Err(BroadcastError::Unsupported)
    ));
    assert!(Api::new(Platform::Kick, "", "").is_ok());
}
