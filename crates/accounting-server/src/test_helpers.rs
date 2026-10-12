use crate::app;
use crate::state::AppState;
use accounting_backend_memory::MemoryBackend;
use accounting_domain::{OrgNumber, SeriesCode, VatPeriod};
use accounting_service::{
    AccountingContext, AccountingOperations, InitCompany, SystemClock, UuidIdGen,
};
use axum::body::Body;
use axum::http::Request;
use axum::response::Response;
use chrono::NaiveDate;
use serde_json::{json, Value};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;
use tower::ServiceExt;
use uuid::Uuid;

pub fn memory_state() -> AppState {
    AppState::new(AccountingContext::new(
        Arc::new(MemoryBackend::new()),
        Arc::new(SystemClock),
        Arc::new(UuidIdGen),
    ))
}

pub struct SeededCompany {
    pub fiscal_year_id: Uuid,
}

/// "Test AB", 559900-0006, Quarterly, series "A", FY 2026-01-01..2026-12-31, BAS chart.
pub async fn seed_company(state: &AppState) -> SeededCompany {
    let input = InitCompany {
        name: "Test AB".into(),
        org_number: OrgNumber::parse("559900-0006").expect("org number"),
        vat_period: Some(VatPeriod::Quarterly),
        default_series: SeriesCode::new("A").expect("series"),
        first_year_start: NaiveDate::from_ymd_opt(2026, 1, 1).expect("date"),
        first_year_end: NaiveDate::from_ymd_opt(2026, 12, 31).expect("date"),
    };
    state.ctx.initialize(input).await.expect("initialize");
    let years = state.ctx.list_fiscal_years().await.expect("years");
    SeededCompany {
        fiscal_year_id: years[0].id().as_uuid(),
    }
}

/// A `PostVoucherRequest` body: series "A", one debit and one credit line, posted_by "test".
pub fn post_request_json(
    date: &str,
    debit_acct: u16,
    credit_acct: u16,
    debit: &str,
    credit: &str,
) -> Value {
    json!({
        "draft": {
            "id": Uuid::new_v4(),
            "series": "A",
            "date": date,
            "description": "Test",
            "lines": [
                {"account": debit_acct, "debit": debit, "credit": "0.00"},
                {"account": credit_acct, "debit": "0.00", "credit": credit},
            ],
            "underlag": [],
            "created_at": "2026-01-01T00:00:00Z",
            "storno_of": null,
        },
        "meta": {"posted_by": "test"},
    })
}

/// Drives one request through the router, JSON-encoding `body` when present.
pub async fn send(state: &AppState, method: &str, uri: &str, body: Option<&Value>) -> Response {
    let mut builder = Request::builder().method(method).uri(uri);
    let body = match body {
        Some(v) => {
            builder = builder.header("content-type", "application/json");
            Body::from(serde_json::to_string(v).expect("encode body"))
        }
        None => Body::empty(),
    };
    app::router(state.clone())
        .oneshot(builder.body(body).expect("request"))
        .await
        .expect("infallible router")
}

/// Like `send` with a raw text body and an explicit content type.
pub async fn send_raw(state: &AppState, method: &str, uri: &str, body: &str) -> Response {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .body(Body::from(body.to_owned()))
        .expect("request");
    app::router(state.clone())
        .oneshot(request)
        .await
        .expect("infallible router")
}

/// An `AuditEventDto` body with a fresh id, the current time and actor "test".
pub fn audit_json(kind: Value) -> Value {
    json!({
        "id": Uuid::new_v4(),
        "at": chrono::Utc::now(),
        "actor": "test",
        "kind": kind,
    })
}

pub async fn json_of(response: Response) -> Value {
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body bytes");
    serde_json::from_slice(&body).expect("json body")
}

pub struct TestServer {
    addr: SocketAddr,
    shutdown_tx: Option<oneshot::Sender<()>>,
    handle: JoinHandle<()>,
}

impl TestServer {
    /// Binds 127.0.0.1:0 before returning, so `base_url` is valid immediately.
    pub async fn start(state: AppState) -> Self {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind");
        let addr = listener.local_addr().expect("local addr");
        let (shutdown_tx, shutdown_rx) = oneshot::channel();
        let router = app::router(state);
        let handle = tokio::spawn(async move {
            let _ = axum::serve(listener, router)
                .with_graceful_shutdown(async {
                    let _ = shutdown_rx.await;
                })
                .await;
        });
        Self {
            addr,
            shutdown_tx: Some(shutdown_tx),
            handle,
        }
    }

    pub fn base_url(&self) -> String {
        format!("http://{}", self.addr)
    }

    pub async fn shutdown(mut self) {
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
        let _ = (&mut self.handle).await;
    }
}

impl Drop for TestServer {
    fn drop(&mut self) {
        self.handle.abort();
    }
}

/// Spawns a server on the current runtime with no guard; it lives until the
/// runtime ends. Returns the base url.
pub async fn spawn_detached(state: AppState) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let addr = listener.local_addr().expect("local addr");
    let router = app::router(state);
    tokio::spawn(async move {
        let _ = axum::serve(listener, router).await;
    });
    format!("http://{addr}")
}
