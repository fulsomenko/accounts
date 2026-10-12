#![allow(dead_code)]
use axum::Router;

pub async fn spawn_stub(router: Router) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let addr = listener.local_addr().expect("addr");
    tokio::spawn(async move {
        let _ = axum::serve(listener, router).await;
    });
    format!("http://{addr}")
}

pub fn health_json(version: Option<&str>) -> serde_json::Value {
    let mut value = serde_json::json!({
        "status": "ok",
        "instance_id": uuid::Uuid::from_u128(9),
    });
    if let Some(v) = version {
        value["version"] = serde_json::json!(v);
    }
    value
}
