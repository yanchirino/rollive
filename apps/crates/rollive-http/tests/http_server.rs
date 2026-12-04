use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};

use axum::Router;
use axum::routing::get;
use rollive_http::HttpServer;

const BODY: &str = "ok";

fn server() -> HttpServer {
    let app = Router::new().route("/", get(|| async { BODY }));
    HttpServer::start(SocketAddr::from(([127, 0, 0, 1], 0)), app).unwrap()
}

#[test]
fn serves_the_app_on_a_free_port() {
    let server = server();
    let mut stream = TcpStream::connect(("127.0.0.1", server.port())).unwrap();
    stream
        .write_all(b"GET / HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n")
        .unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();
    assert!(response.ends_with(BODY));
}

#[test]
fn starts_and_stops_from_inside_an_async_task() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let port = runtime.block_on(async { tokio::spawn(async { server().port() }).await.unwrap() });
    assert!(port > 0);
}
