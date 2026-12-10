mod support;

use rollive_broadcast::{Api, LiveStage};
use rollive_setup::Platform;
use support::{OK, http_server};

#[test]
fn account_categories_and_update() {
    let (base, server) = http_server(vec![
        (OK, r#"{"data":[{"user_id":1,"name":"Jane Doe"}]}"#),
        (
            OK,
            r#"{"data":[{"slug":"janedoe","stream":{"key":"sk_1","url":"rtmps://x"}}]}"#,
        ),
        (OK, r#"{"data":[{"id":15,"name":"Just Chatting"}]}"#),
        (204, ""),
    ]);
    let api = Api::at(Platform::Kick, &base, "", "tok");
    let account = api.account().unwrap();
    assert_eq!(
        (account.channel.as_str(), account.key.as_str()),
        ("janedoe", "sk_1")
    );
    assert_eq!(api.categories("just").unwrap()[0].id, "15");
    api.update(None, "Hola", Some("15")).unwrap();
    api.update(None, "", None).unwrap();
    let seen = server.join().unwrap();
    assert_eq!(seen[2].0, "GET /categories?q=just");
    assert_eq!(
        seen[3],
        (
            "PATCH /channels".into(),
            r#"{"category_id":15,"stream_title":"Hola"}"#.into()
        )
    );
}

#[test]
fn live_reads_the_channel_stream() {
    let (base, server) = http_server(vec![(
        OK,
        r#"{"data":[{"slug":"jane","stream":{"key":"k","is_live":true,"viewer_count":9}}]}"#,
    )]);
    let api = Api::at(Platform::Kick, &base, "", "tok");
    let status = api.live(None).unwrap();
    assert_eq!((status.stage, status.viewers), (LiveStage::Live, Some(9)));
    assert_eq!(server.join().unwrap()[0].0, "GET /channels");
}
