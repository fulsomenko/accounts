#![cfg(feature = "test-helpers")]

use accounting_core::AccountingError;
use accounting_server::error::AppError;
use accounting_server::test_helpers::{
    audit_json, json_of, memory_state, post_request_json, seed_company, send, send_raw,
};
use accounting_service::AccountingOperations;
use axum::response::IntoResponse;
use chrono::NaiveDate;
use serde_json::{json, Value};

fn valid(date: &str) -> Value {
    post_request_json(date, 1510, 3001, "1000.00", "1000.00")
}

async fn rejected(state: &accounting_server::state::AppState, body: &Value) -> Value {
    let response = send(state, "POST", "/v1/vouchers", Some(body)).await;
    assert_eq!(response.status(), 422);
    let error = json_of(response).await;
    assert_eq!(error["code"], "VALIDATION_FAILED");
    error
}

#[tokio::test]
async fn test_post_unbalanced_returns_422_with_detail() {
    let state = memory_state();
    seed_company(&state).await;
    let body = post_request_json("2026-03-15", 1510, 3001, "1000.00", "900.00");
    let error = rejected(&state, &body).await;
    assert!(error["detail"].is_object());
    assert!(error["message"]
        .as_str()
        .unwrap()
        .contains("does not balance"));
}

#[tokio::test]
async fn test_post_on_or_before_locked_through_returns_422() {
    let state = memory_state();
    seed_company(&state).await;
    let lock = NaiveDate::from_ymd_opt(2026, 3, 31).unwrap();
    state.ctx.lock_through(lock).await.unwrap();
    let error = rejected(&state, &valid("2026-03-15")).await;
    assert!(error["message"].as_str().unwrap().contains("period lock"));
}

#[tokio::test]
async fn test_post_outside_any_fiscal_year_returns_422() {
    let state = memory_state();
    seed_company(&state).await;
    rejected(&state, &valid("2030-03-15")).await;
}

#[tokio::test]
async fn test_second_storno_draft_via_port_returns_422_already_stornoed() {
    let state = memory_state();
    seed_company(&state).await;
    let original =
        json_of(send(&state, "POST", "/v1/vouchers", Some(&valid("2026-03-15"))).await).await;
    let storno_draft = || {
        let mut body = post_request_json("2026-03-20", 1510, 3001, "1000.00", "1000.00");
        body["draft"]["lines"] = json!([
            {"account": 1510, "debit": "0.00", "credit": "1000.00"},
            {"account": 3001, "debit": "1000.00", "credit": "0.00"},
        ]);
        body["draft"]["storno_of"] = original["id"].clone();
        body
    };
    let (first, second) = (storno_draft(), storno_draft());
    let ok = send(&state, "POST", "/v1/vouchers", Some(&first)).await;
    assert_eq!(ok.status(), 201);
    let error = rejected(&state, &second).await;
    assert!(error["message"]
        .as_str()
        .unwrap()
        .contains("already stornoed"));
    assert!(error["detail"]["InvalidInput"].is_object());
}

#[tokio::test]
async fn test_malformed_json_returns_validation_failed_envelope() {
    let state = memory_state();
    let response = send_raw(&state, "POST", "/v1/vouchers", "{").await;
    assert_eq!(response.status(), 422);
    let error = json_of(response).await;
    assert_eq!(error["code"], "VALIDATION_FAILED");
    assert!(error["message"].is_string());
}

#[tokio::test]
async fn test_amount_as_json_number_is_rejected_with_validation_failed() {
    let state = memory_state();
    seed_company(&state).await;
    let mut body = valid("2026-03-15");
    body["draft"]["lines"][0]["debit"] = json!(1000);
    let response = send(&state, "POST", "/v1/vouchers", Some(&body)).await;
    assert_eq!(response.status(), 422);
    assert_eq!(json_of(response).await["code"], "VALIDATION_FAILED");
}

#[tokio::test]
async fn test_invalid_path_uuid_returns_validation_failed_envelope() {
    let state = memory_state();
    let response = send(&state, "GET", "/v1/vouchers/not-a-uuid", None).await;
    assert_eq!(response.status(), 422);
    assert_eq!(json_of(response).await["code"], "VALIDATION_FAILED");
}

#[tokio::test]
async fn test_save_draft_with_mismatched_path_id_returns_422() {
    let state = memory_state();
    seed_company(&state).await;
    let draft = valid("2026-03-15")["draft"].clone();
    let audit = audit_json(json!({"type": "draft_created", "id": draft["id"]}));
    let body = json!({"draft": draft, "audit": audit});
    let uri = format!("/v1/drafts/{}", uuid::Uuid::new_v4());
    let response = send(&state, "PUT", &uri, Some(&body)).await;
    assert_eq!(response.status(), 422);
    assert_eq!(json_of(response).await["code"], "VALIDATION_FAILED");
}

#[tokio::test]
async fn test_server_fault_response_has_no_detail() {
    let error = AppError::from(AccountingError::PersistenceError("x".into()));
    let response = error.into_response();
    assert_eq!(response.status(), 500);
    let body = json_of(response).await;
    assert_eq!(body["message"], "internal server error");
    assert!(body.get("detail").is_none());
}
