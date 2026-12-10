use rmcp::ServiceExt;
use rmcp::transport::streamable_http_client::StreamableHttpClientTransportConfig;
use rmcp::transport::{StreamableHttpClientTransport, stdio};

use crate::ProxyServer;

/// Relays this process's stdin and stdout to the agent server at `url` until either side ends.
pub async fn bridge(url: &str, token: &str) -> Result<(), String> {
    let config = StreamableHttpClientTransportConfig::with_uri(url).auth_header(token);
    let app =
        ().serve(StreamableHttpClientTransport::from_config(config))
            .await
            .map_err(|error| error.to_string())?;
    let local = ProxyServer::new(app.peer().clone())
        .serve(stdio())
        .await
        .map_err(|error| error.to_string())?;
    local.waiting().await.map_err(|error| error.to_string())?;
    Ok(())
}
