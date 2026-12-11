use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Mutex;
use std::thread;

use rollive_auth::{
    AuthError, CALLBACK_PORT, Callback, Loopback, Pkce, Provider, SignInOutcome, authorize,
    authorize_url, refresh,
};
use rollive_setup::Platform;

/// Flows bind the fixed callback port, so they cannot overlap.
static CALLBACK: Mutex<()> = Mutex::new(());

fn get(uri: &str) -> String {
    let rest = uri.trim_start_matches("http://");
    let (host, path) = rest.split_once('/').unwrap();
    let mut stream = TcpStream::connect(host).unwrap();
    write!(stream, "GET /{path} HTTP/1.1\r\nHost: {host}\r\n\r\n").unwrap();
    let mut body = String::new();
    stream.read_to_string(&mut body).unwrap();
    body
}

fn provider(token: Option<&'static str>, client_id: Option<&'static str>) -> Provider {
    Provider {
        authorize: "https://id.example.com/authorize",
        token,
        scopes: "chat:read",
        client_id,
        client_secret: Some("s"),
    }
}

fn query(url: &str, key: &str) -> String {
    url::Url::parse(url)
        .unwrap()
        .query_pairs()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.into_owned())
        .unwrap()
}

#[test]
fn pkce_matches_the_rfc_vector() {
    let pkce = Pkce::from_verifier("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk".into());
    assert_eq!(
        pkce.challenge,
        "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
    );
    assert_ne!(Pkce::new().verifier, Pkce::default().verifier);
}

#[test]
fn providers_exist_for_chat_platforms() {
    for platform in [Platform::Twitch, Platform::Youtube, Platform::Kick] {
        assert!(Provider::of(platform).is_some());
    }
    assert!(Provider::of(Platform::Twitch).unwrap().token.is_none());
    assert!(Provider::of(Platform::Custom).is_none());
}

#[test]
fn authorize_url_uses_pkce_only_for_code_flows() {
    let pkce = Pkce::new();
    let code = authorize_url(&provider(Some("t"), None), "id", "http://r", "st", &pkce).unwrap();
    assert_eq!(query(code.as_str(), "response_type"), "code");
    assert_eq!(query(code.as_str(), "code_challenge"), pkce.challenge);
    let implicit = authorize_url(&provider(None, None), "id", "http://r", "st", &pkce).unwrap();
    assert_eq!(query(implicit.as_str(), "response_type"), "token");
    assert!(!implicit.as_str().contains("code_challenge"));
}

#[test]
fn callbacks_need_a_code_or_token() {
    let callback = Callback::from_target("/callback?state=s&code=c&x=1").unwrap();
    assert_eq!(
        (callback.state.as_str(), callback.code.as_deref()),
        ("s", Some("c"))
    );
    let token = Callback::from_target("/callback?access_token=t&state=s").unwrap();
    assert_eq!(token.access_token.as_deref(), Some("t"));
    assert_eq!(Callback::from_target("/callback"), None);
    let denied = Callback::from_target("/callback?error=access_denied&state=s").unwrap();
    assert_eq!(denied.error.as_deref(), Some("access_denied"));
}

#[test]
fn result_pages_carry_their_outcome() {
    for outcome in [SignInOutcome::Connected, SignInOutcome::Failed] {
        let page = outcome.page();
        assert!(page.contains(&format!("<body class=\"{}\">", outcome.as_str())));
    }
}

#[test]
fn loopback_relays_fragments_and_checks_state() {
    let loopback = Loopback::bind(0).unwrap();
    let redirect = loopback.redirect_uri().unwrap();
    let browser = thread::spawn(move || {
        let first = get(&redirect);
        let second = get(&format!("{redirect}?access_token=tok&state=good"));
        (first, second)
    });
    let callback = loopback.wait("good").unwrap();
    let (first, second) = browser.join().unwrap();
    assert!(first.contains("location.hash"));
    assert!(second.contains(SignInOutcome::Connected.as_str()));
    assert_eq!(callback.access_token.as_deref(), Some("tok"));
    let loopback = Loopback::bind(0).unwrap();
    let redirect = loopback.redirect_uri().unwrap();
    let browser = thread::spawn(move || get(&format!("{redirect}?code=c&state=evil")));
    assert!(matches!(loopback.wait("good"), Err(AuthError::Denied)));
    assert!(
        browser
            .join()
            .unwrap()
            .contains(SignInOutcome::Failed.as_str())
    );
    let loopback = Loopback::bind(0).unwrap();
    let redirect = loopback.redirect_uri().unwrap();
    let browser = thread::spawn(move || get(&format!("{redirect}?error=access_denied&state=good")));
    assert!(matches!(loopback.wait("good"), Err(AuthError::Denied)));
    assert!(
        browser
            .join()
            .unwrap()
            .contains(SignInOutcome::Failed.as_str())
    );
}

#[test]
fn implicit_flow_returns_the_token() {
    let _port = CALLBACK.lock().unwrap();
    let token = authorize(&provider(None, Some("id")), |url| {
        let redirect = query(url, "redirect_uri");
        let state = query(url, "state");
        thread::spawn(move || get(&format!("{redirect}?access_token=abc&state={state}")));
    })
    .unwrap();
    assert_eq!(token.access_token, "abc");
    assert!(matches!(
        authorize(&provider(None, None), |_| {}),
        Err(AuthError::NotConfigured)
    ));
}

#[test]
fn code_flow_exchanges_the_code() {
    let _port = CALLBACK.lock().unwrap();
    let server = TcpListener::bind("127.0.0.1:0").unwrap();
    let endpoint: &'static str =
        Box::leak(format!("http://{}/token", server.local_addr().unwrap()).into_boxed_str());
    let exchange = thread::spawn(move || {
        let (mut stream, _) = server.accept().unwrap();
        let mut request = vec![0; 4096];
        let read = stream.read(&mut request).unwrap();
        let body = r#"{"access_token":"xyz","refresh_token":"r"}"#;
        write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        )
        .unwrap();
        String::from_utf8_lossy(&request[..read]).into_owned()
    });
    let token = authorize(&provider(Some(endpoint), Some("id")), |url| {
        let redirect = query(url, "redirect_uri");
        let state = query(url, "state");
        thread::spawn(move || get(&format!("{redirect}?code=the-code&state={state}")));
    })
    .unwrap();
    assert_eq!(token.access_token, "xyz");
    assert_eq!(token.refresh_token.as_deref(), Some("r"));
    let request = exchange.join().unwrap();
    assert!(request.contains("code=the-code"));
    assert!(request.contains("code_verifier="));
    assert!(request.contains("client_secret=s"));
}

#[test]
fn refresh_keeps_the_old_refresh_token_unless_rotated() {
    let server = TcpListener::bind("127.0.0.1:0").unwrap();
    let endpoint: &'static str =
        Box::leak(format!("http://{}/token", server.local_addr().unwrap()).into_boxed_str());
    let exchange = thread::spawn(move || {
        let (mut stream, _) = server.accept().unwrap();
        let mut request = vec![0; 4096];
        let read = stream.read(&mut request).unwrap();
        let body = r#"{"access_token":"new"}"#;
        write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        )
        .unwrap();
        String::from_utf8_lossy(&request[..read]).into_owned()
    });
    let token = refresh(&provider(Some(endpoint), Some("id")), "old").unwrap();
    assert_eq!(token.access_token, "new");
    assert_eq!(token.refresh_token.as_deref(), Some("old"));
    let request = exchange.join().unwrap();
    assert!(request.contains("grant_type=refresh_token"));
    assert!(request.contains("refresh_token=old"));
    assert!(matches!(
        refresh(&provider(None, Some("id")), "old"),
        Err(AuthError::Denied)
    ));
}

#[test]
fn flows_answer_on_the_registered_port() {
    let _port = CALLBACK.lock().unwrap();
    let loopback = Loopback::bind(CALLBACK_PORT).unwrap();
    assert_eq!(
        loopback.redirect_uri().unwrap(),
        format!("http://localhost:{CALLBACK_PORT}/callback")
    );
    assert!(matches!(
        Loopback::bind(CALLBACK_PORT),
        Err(AuthError::Io(_))
    ));
}
