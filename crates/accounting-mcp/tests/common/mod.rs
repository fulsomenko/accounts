#![allow(dead_code)]

use accounting_domain::{OrgNumber, SeriesCode, VatPeriod};
use accounting_mcp::AccountingMcpServer;
use accounting_service::{
    default_registry, open_context, AccountingContext, AccountingOperations, InitCompany,
};
use chrono::NaiveDate;
use rmcp::model::{CallToolRequestParam, ErrorCode};
use rmcp::service::RunningService;
use rmcp::{RoleClient, ServiceError, ServiceExt};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Arc;
use tempfile::TempDir;

pub struct Harness {
    pub client: RunningService<RoleClient, ()>,
    pub ctx: Arc<AccountingContext>,
    _server: tokio::task::JoinHandle<anyhow::Result<()>>,
}

async fn serve(ctx: Arc<AccountingContext>) -> Harness {
    let (server_io, client_io) = tokio::io::duplex(64 * 1024);
    let server = AccountingMcpServer::new(ctx.clone());
    let handle = tokio::spawn(async move {
        server.serve(server_io).await?.waiting().await?;
        anyhow::Ok(())
    });
    let client = ().serve(client_io).await.expect("client handshake");
    Harness {
        client,
        ctx,
        _server: handle,
    }
}

async fn memory_context() -> AccountingContext {
    open_context("memory:", &default_registry())
        .await
        .expect("memory context")
        .with_actor("mcp")
}

pub async fn harness() -> Harness {
    serve(Arc::new(memory_context().await)).await
}

async fn initialized_context() -> AccountingContext {
    let ctx = memory_context().await;
    ctx.initialize(InitCompany {
        name: "Test AB".into(),
        org_number: OrgNumber::parse("556677-8899").expect("org number"),
        vat_period: Some(VatPeriod::Quarterly),
        default_series: SeriesCode::new("A").expect("series"),
        first_year_start: NaiveDate::from_ymd_opt(2026, 1, 1).expect("date"),
        first_year_end: NaiveDate::from_ymd_opt(2026, 12, 31).expect("date"),
    })
    .await
    .expect("initialize");
    ctx
}

pub async fn seeded() -> Harness {
    serve(Arc::new(initialized_context().await)).await
}

pub async fn call(h: &Harness, tool: &str, args: Value) -> Result<Value, ServiceError> {
    let result = h
        .client
        .call_tool(CallToolRequestParam {
            name: tool.to_string().into(),
            arguments: args.as_object().cloned(),
        })
        .await?;
    let text = result
        .content
        .first()
        .and_then(|c| c.raw.as_text())
        .map(|t| t.text.clone())
        .expect("text content");
    Ok(serde_json::from_str(&text).expect("json body"))
}

pub async fn ok(h: &Harness, tool: &str, args: Value) -> Value {
    match call(h, tool, args).await {
        Ok(v) => v,
        Err(e) => panic!("{tool} failed: {e}"),
    }
}

pub fn error_code(e: &ServiceError) -> Option<ErrorCode> {
    match e {
        ServiceError::McpError(data) => Some(data.code),
        _ => None,
    }
}

pub fn error_message(e: &ServiceError) -> String {
    match e {
        ServiceError::McpError(data) => data.message.to_string(),
        other => other.to_string(),
    }
}

pub fn sale_args(date: &str) -> Value {
    json!({
        "date": date,
        "description": "Sale",
        "lines": [
            {"account": 1510, "debit": "12500"},
            {"account": 3001, "credit": "10000", "vat_code": "out25"},
            {"account": 2610, "credit": "2500"}
        ]
    })
}

pub fn simple_args(date: &str, amount: &str) -> Value {
    json!({
        "date": date,
        "description": "Simple",
        "lines": [
            {"account": 1930, "debit": amount},
            {"account": 3001, "credit": amount}
        ]
    })
}

pub async fn first_year_id(h: &Harness) -> String {
    let years = ok(h, "list_fiscal_years", json!({})).await;
    years[0]["id"].as_str().expect("year id").to_string()
}

pub async fn close_year(h: &Harness, year: &str) -> Value {
    let args = json!({"fiscal_year_id": year, "confirm_irreversible": true});
    ok(h, "close_fiscal_year", args).await
}

#[derive(Clone, Copy)]
pub enum Setup {
    Seeded,
    WithDraft,
    WithPosted,
    ClosedYear,
    WithSieFile,
}

pub struct Fixture {
    pub h: Harness,
    pub dir: TempDir,
    pub fiscal_year_id: String,
    pub draft_id: Option<String>,
    pub voucher_id: Option<String>,
    pub sie_file: Option<PathBuf>,
}

pub struct CallCase {
    pub tool: &'static str,
    pub setup: Setup,
    pub args: fn(&Fixture) -> Value,
}

async fn base(h: Harness) -> Fixture {
    let fiscal_year_id = first_year_id(&h).await;
    Fixture {
        h,
        dir: TempDir::new().expect("tempdir"),
        fiscal_year_id,
        draft_id: None,
        voucher_id: None,
        sie_file: None,
    }
}

async fn with_posted(f: &mut Fixture) {
    let v = ok(&f.h, "record_voucher", sale_args("2026-03-15")).await;
    f.voucher_id = v["id"].as_str().map(String::from);
}

async fn with_sie_file(f: &mut Fixture) {
    with_posted(f).await;
    let path = f.dir.path().join("books.se");
    let args = json!({"fiscal_year_id": f.fiscal_year_id, "output_path": path});
    ok(&f.h, "export_sie4", args).await;
    f.sie_file = Some(path);
    f.h = seeded().await;
    f.fiscal_year_id = first_year_id(&f.h).await;
}

pub async fn fixture(setup: Setup) -> Fixture {
    let mut f = base(seeded().await).await;
    match setup {
        Setup::Seeded => {}
        Setup::WithDraft => {
            let d = ok(&f.h, "create_draft", simple_args("2026-03-15", "500")).await;
            f.draft_id = d["id"].as_str().map(String::from);
        }
        Setup::WithPosted => with_posted(&mut f).await,
        Setup::ClosedYear => {
            with_posted(&mut f).await;
            close_year(&f.h, &f.fiscal_year_id).await;
        }
        Setup::WithSieFile => with_sie_file(&mut f).await,
    }
    f
}
