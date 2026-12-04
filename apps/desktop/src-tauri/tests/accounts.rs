use std::cell::Cell;

use rollive_auth::Token;
use rollive_broadcast::{Account, BroadcastError};
use rollive_desktop::accounts::{link_account, retry_unauthorized, unlink_account};
use rollive_setup::{Destination, Platform};

fn account(name: &str) -> Account {
    Account {
        name: name.into(),
        channel: name.to_lowercase(),
        key: "k".into(),
    }
}

#[test]
fn connecting_reuses_the_platform_destination() {
    let custom = Destination::new(Platform::Custom, "Casa", "rtmp://casa/app");
    let mut all = vec![custom.clone()];
    let id = link_account(&mut all, Platform::Kick, &account("Jane Doe"));
    assert_eq!(all.len(), 2);
    assert_eq!(
        (all[1].name.as_str(), all[1].channel.as_str()),
        ("Jane Doe", "jane doe")
    );
    assert_eq!(link_account(&mut all, Platform::Kick, &account("Otro")), id);
    assert_eq!((all.len(), all[1].name.as_str()), (2, "Otro"));
    assert_eq!(unlink_account(&mut all, Platform::Kick), [id]);
    assert_eq!(all, [custom]);
}

#[test]
fn an_expired_token_is_renewed_once() {
    let calls = Cell::new(0);
    let call = |token: &str| {
        calls.set(calls.get() + 1);
        if token == "old" {
            Err(BroadcastError::Unauthorized)
        } else {
            Ok(token.to_string())
        }
    };
    let renewed = Token {
        access_token: "new".into(),
        refresh_token: None,
    };
    assert_eq!(
        retry_unauthorized("old", call, || Some(renewed)).unwrap(),
        "new"
    );
    assert_eq!(calls.get(), 2);
    assert!(matches!(
        retry_unauthorized("old", call, || None),
        Err(BroadcastError::Unauthorized)
    ));
    assert_eq!(
        retry_unauthorized("ok", call, || unreachable!()).unwrap(),
        "ok"
    );
}
