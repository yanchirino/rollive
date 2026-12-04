use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream};
use std::sync::Arc;

use axum::Router;
use axum::routing::get;
use rollive_http::{HttpServer, tls_identity};
use rustls::crypto::aws_lc_rs;
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, ServerName};
use rustls::{ClientConfig, ClientConnection, RootCertStore, StreamOwned};

const HOST: &str = "localhost";

#[test]
fn serves_https_with_a_certificate_that_survives_restarts() {
    let dir = tempfile::tempdir().unwrap();
    let hosts = [HOST.to_string()];
    let tls = tls_identity(dir.path(), &hosts).unwrap();
    let first = std::fs::read(dir.path().join("cert.pem")).unwrap();
    tls_identity(dir.path(), &hosts).unwrap();
    assert_eq!(std::fs::read(dir.path().join("cert.pem")).unwrap(), first);

    let app = Router::new().route("/", get(|| async { "hola" }));
    let addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 0);
    let server = HttpServer::start_tls(addr, app, tls).unwrap();

    let mut roots = RootCertStore::empty();
    roots
        .add(CertificateDer::from_pem_slice(&first).unwrap())
        .unwrap();
    let client = ClientConfig::builder_with_provider(Arc::new(aws_lc_rs::default_provider()))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_root_certificates(roots)
        .with_no_client_auth();
    let connection =
        ClientConnection::new(Arc::new(client), ServerName::try_from(HOST).unwrap()).unwrap();
    let socket = TcpStream::connect(("127.0.0.1", server.port())).unwrap();
    let mut stream = StreamOwned::new(connection, socket);
    write!(
        stream,
        "GET / HTTP/1.1\r\nHost: {HOST}\r\nConnection: close\r\n\r\n"
    )
    .unwrap();
    let mut response = String::new();
    let _ = stream.read_to_string(&mut response);
    assert!(response.contains("hola"));
}
