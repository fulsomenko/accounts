mod common;

use common::{
    call, close_year, error_code, first_year_id, fixture, ok, seeded, simple_args, Setup,
};
use rmcp::model::ErrorCode;
use serde_json::json;

#[tokio::test]
async fn test_export_sie4_writes_file_and_reports_size() {
    let f = fixture(Setup::WithPosted).await;
    let path = f.dir.path().join("books.se");
    let args = json!({"fiscal_year_id": f.fiscal_year_id, "output_path": path});
    let out = ok(&f.h, "export_sie4", args).await;
    let bytes = std::fs::read(&path).expect("file written");
    assert_eq!(out["files"][0]["bytes"], bytes.len());
    assert!(bytes.starts_with(b"#FLAGGA"));
}

#[tokio::test]
async fn test_export_rejects_relative_path_as_invalid_params() {
    let f = fixture(Setup::Seeded).await;
    let args = json!({"fiscal_year_id": f.fiscal_year_id, "output_path": "books.se"});
    let err = call(&f.h, "export_sie4", args).await.expect_err("relative");
    assert_eq!(error_code(&err), Some(ErrorCode::INVALID_PARAMS));
}

#[tokio::test]
async fn test_import_sie4_round_trips_exported_file_into_fresh_context() {
    let f = fixture(Setup::WithSieFile).await;
    let args = json!({"input_path": f.sie_file});
    let summary = ok(&f.h, "import_sie4", args).await;
    assert_eq!(
        summary["posted_imported"].as_array().expect("array").len(),
        1
    );
    let vouchers = ok(&f.h, "list_vouchers", json!({})).await;
    assert_eq!(vouchers.as_array().expect("array").len(), 1);
}

fn ink2_args(f: &common::Fixture) -> serde_json::Value {
    json!({"fiscal_year_id": f.fiscal_year_id, "output_dir": f.dir.path().join("sru"),
        "postnr": "11122", "postort": "Stockholm",
        "uppdragstagare_bitratt": false, "reviderad": false})
}

#[tokio::test]
async fn test_export_ink2_sru_writes_info_and_blanketter() {
    let f = fixture(Setup::ClosedYear).await;
    let out = ok(&f.h, "export_ink2_sru", ink2_args(&f)).await;
    let files = out["files"].as_array().expect("files");
    assert_eq!(files.len(), 2);
    for file in files {
        let path = file["path"].as_str().expect("path");
        assert!(std::path::Path::new(path).exists(), "{path}");
    }
}

#[tokio::test]
async fn test_export_ink2_sru_on_open_year_is_invalid_params() {
    let f = fixture(Setup::Seeded).await;
    let err = call(&f.h, "export_ink2_sru", ink2_args(&f))
        .await
        .expect_err("open year");
    assert_eq!(error_code(&err), Some(ErrorCode::INVALID_PARAMS));
}

#[tokio::test]
async fn test_render_k2_returns_markdown_and_writes_file() {
    let h = seeded().await;
    ok(&h, "record_voucher", simple_args("2026-03-15", "1000")).await;
    let year = first_year_id(&h).await;
    close_year(&h, &year).await;
    let dir = tempfile::TempDir::new().expect("tempdir");
    let path = dir.path().join("ar.md");
    let args = json!({"fiscal_year_id": year, "output_path": path,
        "allmant_om_verksamheten": "Konsultverksamhet", "vasentliga_handelser": "Inga",
        "medelantal_anstallda": 1, "styrelse": ["Anna Andersson"]});
    let out = ok(&h, "render_k2", args).await;
    let written = std::fs::read_to_string(&path).expect("file written");
    assert_eq!(out["markdown"], written);
    assert!(written.contains("Konsultverksamhet"));
}
