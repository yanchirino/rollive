use std::sync::Arc;

use rmcp::ServiceExt;
use rmcp::model::CallToolRequestParams;
use rmcp::transport::StreamableHttpClientTransport;
use rmcp::transport::streamable_http_client::StreamableHttpClientTransportConfig;
use rollive_mcp::{McpServer, ProxyServer, ToolInfo, Tools};
use serde_json::{Value, json};

const TOKEN: &str = "agent-token";

struct Echo;

impl Tools for Echo {
    fn list(&self) -> Vec<ToolInfo> {
        let schema = json!({ "type": "object", "properties": { "word": { "type": "string" } } });
        vec![ToolInfo {
            name: "echo",
            description: "Repeats a word.",
            input_schema: schema.as_object().unwrap().clone(),
        }]
    }

    fn call(&self, name: &str, args: Value) -> Result<Value, String> {
        match name {
            "echo" => Ok(args["word"].clone()),
            _ => Err(format!("unknown operation {name}")),
        }
    }
}

fn client_transport(
    server: &McpServer,
    token: &str,
) -> StreamableHttpClientTransport<reqwest::Client> {
    StreamableHttpClientTransport::from_config(
        StreamableHttpClientTransportConfig::with_uri(server.url()).auth_header(token),
    )
}

#[tokio::test(flavor = "multi_thread")]
async fn agents_list_and_call_the_tools() {
    let server = McpServer::start(Arc::new(Echo), TOKEN.into()).unwrap();
    let client = ().serve(client_transport(&server, TOKEN)).await.unwrap();
    let tools = client.list_all_tools().await.unwrap();
    assert_eq!(tools.len(), 1);
    assert_eq!(tools[0].name, "echo");
    assert_eq!(tools[0].description.as_deref(), Some("Repeats a word."));
    let args = json!({ "word": "hola" }).as_object().unwrap().clone();
    let result = client
        .call_tool(CallToolRequestParams::new("echo").with_arguments(args))
        .await
        .unwrap();
    assert_ne!(result.is_error, Some(true));
    assert_eq!(result.content[0].as_text().unwrap().text, "\"hola\"");
    let failed = client
        .call_tool(CallToolRequestParams::new("nope"))
        .await
        .unwrap();
    assert_eq!(failed.is_error, Some(true));
    assert_eq!(
        failed.content[0].as_text().unwrap().text,
        "unknown operation nope"
    );
    client.cancel().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn several_agents_connect_at_once() {
    let server = McpServer::start(Arc::new(Echo), TOKEN.into()).unwrap();
    let first = ().serve(client_transport(&server, TOKEN)).await.unwrap();
    let second = ().serve(client_transport(&server, TOKEN)).await.unwrap();
    assert_eq!(first.list_all_tools().await.unwrap().len(), 1);
    assert_eq!(second.list_all_tools().await.unwrap().len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_wrong_or_missing_token_is_refused() {
    let server = McpServer::start(Arc::new(Echo), TOKEN.into()).unwrap();
    assert!(().serve(client_transport(&server, "wrong")).await.is_err());
    let status = reqwest::Client::new()
        .post(server.url())
        .send()
        .await
        .unwrap()
        .status();
    assert_eq!(status, reqwest::StatusCode::UNAUTHORIZED);
}

#[test]
fn listens_on_loopback_only() {
    let server = McpServer::start(Arc::new(Echo), TOKEN.into()).unwrap();
    assert!(server.url().starts_with("http://127.0.0.1:"));
    let outside = std::net::UdpSocket::bind("0.0.0.0:0")
        .and_then(|socket| socket.connect("192.0.2.1:9").map(|()| socket))
        .and_then(|socket| socket.local_addr());
    if let Ok(address) = outside {
        let reached = std::net::TcpStream::connect((address.ip(), server.port()));
        assert!(reached.is_err());
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn stopping_the_server_ends_open_sessions() {
    let server = McpServer::start(Arc::new(Echo), TOKEN.into()).unwrap();
    let client = ().serve(client_transport(&server, TOKEN)).await.unwrap();
    drop(server);
    assert!(client.list_all_tools().await.is_err());
}

#[tokio::test(flavor = "multi_thread")]
async fn the_proxy_relays_tools_to_the_app_server() {
    let server = McpServer::start(Arc::new(Echo), TOKEN.into()).unwrap();
    let app = ().serve(client_transport(&server, TOKEN)).await.unwrap();
    let (agent_side, proxy_side) = tokio::io::duplex(64 * 1024);
    let proxy = ProxyServer::new(app.peer().clone());
    tokio::spawn(async move {
        if let Ok(running) = proxy.serve(proxy_side).await {
            let _ = running.waiting().await;
        }
    });
    let agent = ().serve(agent_side).await.unwrap();
    assert_eq!(agent.list_all_tools().await.unwrap()[0].name, "echo");
    let args = json!({ "word": "puente" }).as_object().unwrap().clone();
    let result = agent
        .call_tool(CallToolRequestParams::new("echo").with_arguments(args))
        .await
        .unwrap();
    assert_eq!(result.content[0].as_text().unwrap().text, "\"puente\"");
}
