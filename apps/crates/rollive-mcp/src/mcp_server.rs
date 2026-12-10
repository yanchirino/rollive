use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;

use axum::Router;
use axum::extract::{Request, State};
use axum::http::{StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::Response;
use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
use rmcp::transport::streamable_http_server::{StreamableHttpServerConfig, StreamableHttpService};
use rollive_http::{HttpServer, matches};

use crate::{CatalogServer, Tools};

pub const MCP_PATH: &str = "/mcp";
const BEARER: &str = "Bearer ";

/// The agent server: loopback only, every request carrying the token; stops when dropped,
/// closing every open session.
#[derive(Debug)]
pub struct McpServer {
    http: HttpServer,
}

impl McpServer {
    pub fn start<T: Tools>(tools: Arc<T>, token: String) -> std::io::Result<Self> {
        let service = StreamableHttpService::new(
            move || Ok(CatalogServer::new(Arc::clone(&tools))),
            Arc::new(LocalSessionManager::default()),
            StreamableHttpServerConfig::default(),
        );
        let app = Router::new()
            .nest_service(MCP_PATH, service)
            .layer(middleware::from_fn_with_state(Arc::new(token), authorize));
        let http = HttpServer::start(SocketAddr::from((Ipv4Addr::LOCALHOST, 0)), app)?;
        Ok(Self { http })
    }

    pub fn port(&self) -> u16 {
        self.http.port()
    }

    pub fn url(&self) -> String {
        format!("http://{}:{}{MCP_PATH}", Ipv4Addr::LOCALHOST, self.port())
    }
}

async fn authorize(
    State(token): State<Arc<String>>,
    request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let given = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix(BEARER))
        .unwrap_or_default();
    if matches(given, &token) {
        Ok(next.run(request).await)
    } else {
        Err(StatusCode::UNAUTHORIZED)
    }
}
