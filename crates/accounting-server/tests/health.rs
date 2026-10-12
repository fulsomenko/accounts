#![cfg(feature = "test-helpers")]

use accounting_api::ApiError;
use accounting_core::ACCOUNTING_VERSION;
use accounting_server::test_helpers::{json_of, memory_state, send, TestServer};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use uuid::Uuid;

#[tokio::test]
async fn test_health_route_returns_ok_with_version() {
    let state = memory_state();
    let response = send(&state, "GET", "/health", None).await;
    assert_eq!(response.status(), 200);
    let body = json_of(response).await;
    assert_eq!(body["status"], "ok");
    assert_eq!(body["version"], ACCOUNTING_VERSION);
    assert!(body["instance_id"]
        .as_str()
        .unwrap()
        .parse::<Uuid>()
        .is_ok());
}

#[tokio::test]
async fn test_health_instance_id_is_stable_across_requests() {
    let state = memory_state();
    let first = json_of(send(&state, "GET", "/health", None).await).await;
    let second = json_of(send(&state, "GET", "/health", None).await).await;
    assert_eq!(first["instance_id"], second["instance_id"]);
    assert_eq!(first["instance_id"], state.instance_id.to_string());
}

#[tokio::test]
async fn test_router_unknown_path_returns_404() {
    let state = memory_state();
    let response = send(&state, "GET", "/v1/no-such-route", None).await;
    assert_eq!(response.status(), 404);
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    assert!(serde_json::from_slice::<ApiError>(&bytes).is_err());
}

#[tokio::test]
async fn test_test_server_serves_health_over_a_real_socket() {
    let server = TestServer::start(memory_state()).await;
    let addr = server.base_url().trim_start_matches("http://").to_owned();
    let mut stream = tokio::net::TcpStream::connect(&addr).await.unwrap();
    stream
        .write_all(b"GET /health HTTP/1.1\r\nHost: test\r\nConnection: close\r\n\r\n")
        .await
        .unwrap();
    let mut raw = String::new();
    stream.read_to_string(&mut raw).await.unwrap();
    let status_line = raw.lines().next().unwrap();
    assert!(status_line.contains("200"), "{status_line}");
    server.shutdown().await;
}
