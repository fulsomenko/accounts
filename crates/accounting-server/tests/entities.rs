#![cfg(feature = "test-helpers")]

use accounting_domain::audit::{AuditEvent, AuditEventId, AuditKind};
use accounting_domain::chart::Account;
use accounting_domain::AccountNumber;
use accounting_server::state::AppState;
use accounting_server::test_helpers::{
    audit_json, json_of, memory_state, post_request_json, seed_company, send,
};
use chrono::{TimeZone, Utc};
use serde_json::{json, Value};
use uuid::Uuid;

fn create_account_body(number: u16, name: &str) -> Value {
    json!({
        "account": {"number": number, "name": name},
        "audit": audit_json(json!({"type": "account_created", "number": number})),
    })
}

fn settings_body(name: &str) -> Value {
    json!({
        "settings": {
            "name": name,
            "org_number": "5599000006",
            "vat_period": "quarterly",
            "default_series": "A",
        },
        "audit": audit_json(json!({"type": "settings_changed"})),
    })
}

#[tokio::test]
async fn test_create_account_then_get_returns_it_with_derived_class() {
    let state = memory_state();
    let body = create_account_body(2081, "Aktiekapital");
    let created = send(&state, "POST", "/v1/accounts", Some(&body)).await;
    assert_eq!(created.status(), 201);
    let fetched = json_of(send(&state, "GET", "/v1/accounts/2081", None).await).await;
    assert_eq!(fetched["name"], "Aktiekapital");
    assert_eq!(fetched["class"], "equity");
}

#[tokio::test]
async fn test_create_duplicate_account_returns_409_conflict() {
    let state = memory_state();
    let body = create_account_body(1930, "Bank");
    send(&state, "POST", "/v1/accounts", Some(&body)).await;
    let again = create_account_body(1930, "Bank");
    let response = send(&state, "POST", "/v1/accounts", Some(&again)).await;
    assert_eq!(response.status(), 409);
}

#[tokio::test]
async fn test_deactivate_account_then_post_to_it_returns_422() {
    let state = memory_state();
    seed_company(&state).await;
    let body = json!({
        "active": false,
        "audit": audit_json(json!({"type": "account_deactivated", "number": 1510})),
    });
    let response = send(&state, "PUT", "/v1/accounts/1510/active", Some(&body)).await;
    assert_eq!(response.status(), 204);
    let post = post_request_json("2026-03-15", 1510, 3001, "10.00", "10.00");
    let rejected = send(&state, "POST", "/v1/vouchers", Some(&post)).await;
    assert_eq!(rejected.status(), 422);
}

#[tokio::test]
async fn test_seed_chart_on_empty_backend_returns_written_count() {
    let state = memory_state();
    let body = json!({
        "accounts": [{"number": 1930, "name": "Bank"}, {"number": 3001, "name": "Försäljning"}],
        "audit": audit_json(json!({"type": "chart_seeded", "count": 2})),
    });
    let response = send(&state, "POST", "/v1/accounts/seed", Some(&body)).await;
    assert_eq!(response.status(), 201);
    assert_eq!(json_of(response).await["written"], 2);
}

#[tokio::test]
async fn test_get_settings_before_any_put_returns_404() {
    let state = memory_state();
    let response = send(&state, "GET", "/v1/settings", None).await;
    assert_eq!(response.status(), 404);
    assert_eq!(json_of(response).await["code"], "NOT_FOUND");
}

#[tokio::test]
async fn test_put_settings_then_get_round_trips() {
    let state = memory_state();
    let put = send(
        &state,
        "PUT",
        "/v1/settings",
        Some(&settings_body("Exempel AB")),
    )
    .await;
    assert_eq!(put.status(), 200);
    let fetched = json_of(send(&state, "GET", "/v1/settings", None).await).await;
    assert_eq!(fetched["name"], "Exempel AB");
    assert_eq!(fetched["org_number"], "5599000006");
    assert_eq!(fetched["vat_period"], "quarterly");
}

#[tokio::test]
async fn test_create_fiscal_year_then_get_and_list_contain_it() {
    let state = memory_state();
    let id = Uuid::new_v4();
    let body = json!({
        "fiscal_year": {"id": id, "start": "2026-01-01", "end": "2026-12-31", "status": "open"},
        "audit": audit_json(json!({"type": "fiscal_year_created", "id": id})),
    });
    let created = send(&state, "POST", "/v1/fiscal-years", Some(&body)).await;
    assert_eq!(created.status(), 201);
    let fetched = json_of(send(&state, "GET", &format!("/v1/fiscal-years/{id}"), None).await).await;
    assert_eq!(fetched["start"], "2026-01-01");
    let listed = json_of(send(&state, "GET", "/v1/fiscal-years", None).await).await;
    assert_eq!(listed.as_array().unwrap().len(), 1);
    assert_eq!(listed[0]["id"], id.to_string());
}

#[tokio::test]
async fn test_save_list_delete_draft_cycle() {
    let state = memory_state();
    seed_company(&state).await;
    let draft = post_request_json("2026-03-15", 1510, 3001, "10.00", "10.00")["draft"].clone();
    let id = draft["id"].as_str().unwrap().to_owned();
    let save = json!({
        "draft": draft,
        "audit": audit_json(json!({"type": "draft_created", "id": id})),
    });
    let saved = send(&state, "PUT", &format!("/v1/drafts/{id}"), Some(&save)).await;
    assert_eq!(saved.status(), 200);
    let listed = json_of(send(&state, "GET", "/v1/drafts", None).await).await;
    assert_eq!(listed.as_array().unwrap().len(), 1);
    let delete = json!({"audit": audit_json(json!({"type": "draft_deleted", "id": id}))});
    let uri = format!("/v1/drafts/{id}/delete");
    assert_eq!(
        send(&state, "POST", &uri, Some(&delete)).await.status(),
        204
    );
    let after = json_of(send(&state, "GET", "/v1/drafts", None).await).await;
    assert_eq!(after, json!([]));
}

#[tokio::test]
async fn test_audit_events_list_contains_voucher_posted_after_post() {
    let state = memory_state();
    seed_company(&state).await;
    let post = post_request_json("2026-03-15", 1510, 3001, "10.00", "10.00");
    send(&state, "POST", "/v1/vouchers", Some(&post)).await;
    let events = json_of(send(&state, "GET", "/v1/audit-events", None).await).await;
    let has_posted = events
        .as_array()
        .unwrap()
        .iter()
        .any(|e| e["kind"]["type"] == "voucher_posted");
    assert!(has_posted);
}

#[tokio::test]
async fn test_audit_limit_query_returns_most_recent() {
    let state = memory_state();
    seed_company(&state).await;
    let all = json_of(send(&state, "GET", "/v1/audit-events", None).await).await;
    let limited = json_of(send(&state, "GET", "/v1/audit-events?limit=2", None).await).await;
    let all = all.as_array().unwrap();
    assert!(all.len() > 2);
    assert_eq!(
        limited.as_array().unwrap().as_slice(),
        &all[all.len() - 2..]
    );
}

async fn seed_timed_events(state: &AppState) {
    for (hour, number) in [(10, 1000), (11, 1001), (12, 1002)] {
        let at = Utc.with_ymd_and_hms(2026, 3, 1, hour, 0, 0).unwrap();
        let account = Account::new(AccountNumber::new(number).unwrap(), "Konto").unwrap();
        let event = AuditEvent {
            id: AuditEventId::from(Uuid::new_v4()),
            at,
            actor: "test".into(),
            kind: AuditKind::AccountCreated {
                number: account.number,
            },
        };
        state
            .backend()
            .create_account(account, event)
            .await
            .unwrap();
    }
}

async fn audit_numbers(state: &AppState, query: &str) -> Vec<u64> {
    let uri = format!("/v1/audit-events?{query}");
    let events = json_of(send(state, "GET", &uri, None).await).await;
    let numbers = |e: &Value| e["kind"]["number"].as_u64().unwrap();
    events.as_array().unwrap().iter().map(numbers).collect()
}

#[tokio::test]
async fn test_audit_query_from_and_to_are_inclusive() {
    let state = memory_state();
    seed_timed_events(&state).await;
    let at = "2026-03-01T11:00:00Z";
    assert_eq!(
        audit_numbers(&state, &format!("from={at}&to={at}")).await,
        [1001]
    );
    assert_eq!(
        audit_numbers(&state, &format!("from={at}")).await,
        [1001, 1002]
    );
    assert_eq!(
        audit_numbers(&state, &format!("to={at}")).await,
        [1000, 1001]
    );
}

#[tokio::test]
async fn test_close_year_then_post_into_it_returns_422() {
    let state = memory_state();
    let seeded = seed_company(&state).await;
    let body = json!({
        "closing": [],
        "expected_posted_count": 0,
        "meta": {"posted_by": "test"},
    });
    let uri = format!("/v1/fiscal-years/{}/close", seeded.fiscal_year_id);
    assert_eq!(send(&state, "POST", &uri, Some(&body)).await.status(), 200);
    let post = post_request_json("2026-03-15", 1510, 3001, "10.00", "10.00");
    let response = send(&state, "POST", "/v1/vouchers", Some(&post)).await;
    assert_eq!(response.status(), 422);
    let error = json_of(response).await;
    assert!(error["message"]
        .as_str()
        .unwrap()
        .contains("closed fiscal year"));
}
