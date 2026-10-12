#![cfg(feature = "test-helpers")]

use accounting_server::test_helpers::{
    audit_json, json_of, memory_state, post_request_json, seed_company, send,
};
use chrono::{DateTime, Utc};
use serde_json::{json, Value};

async fn post_ok(state: &accounting_server::state::AppState, body: &Value) -> Value {
    let response = send(state, "POST", "/v1/vouchers", Some(body)).await;
    assert_eq!(response.status(), 201);
    json_of(response).await
}

fn valid(date: &str) -> Value {
    post_request_json(date, 1510, 3001, "1000.00", "1000.00")
}

#[tokio::test]
async fn test_post_voucher_then_fetch_returns_number_a1() {
    let state = memory_state();
    seed_company(&state).await;
    let posted = post_ok(&state, &valid("2026-03-15")).await;
    assert_eq!(posted["number"]["display"], "A1");
    assert_eq!(posted["number"]["seq"], 1);
    let uri = format!("/v1/vouchers/{}", posted["id"].as_str().unwrap());
    let fetched = json_of(send(&state, "GET", &uri, None).await).await;
    assert_eq!(fetched, posted);
}

#[tokio::test]
async fn test_rejected_post_consumes_no_number_and_next_post_is_a2() {
    let state = memory_state();
    seed_company(&state).await;
    let first = post_ok(&state, &valid("2026-03-15")).await;
    assert_eq!(first["number"]["display"], "A1");

    let unbalanced = post_request_json("2026-03-16", 1510, 3001, "1000.00", "900.00");
    let rejected = send(&state, "POST", "/v1/vouchers", Some(&unbalanced)).await;
    assert_eq!(rejected.status(), 422);
    let error = json_of(rejected).await;
    assert_eq!(error["code"], "VALIDATION_FAILED");
    assert!(error["message"]
        .as_str()
        .unwrap()
        .contains("does not balance"));
    assert!(error.get("detail").is_some());

    let second = post_ok(&state, &valid("2026-03-17")).await;
    assert_eq!(second["number"]["display"], "A2");
}

#[tokio::test]
async fn test_posted_amounts_are_two_decimal_strings() {
    let state = memory_state();
    seed_company(&state).await;
    let posted = post_ok(&state, &valid("2026-03-15")).await;
    assert_eq!(posted["lines"][0]["debit"], "1000.00");
}

#[tokio::test]
async fn test_registered_at_is_server_time() {
    let state = memory_state();
    seed_company(&state).await;
    let posted = post_ok(&state, &valid("2026-03-15")).await;
    let at: DateTime<Utc> = posted["registered_at"].as_str().unwrap().parse().unwrap();
    assert!((Utc::now() - at).num_seconds().abs() < 60);
}

#[tokio::test]
async fn test_list_vouchers_filters_by_series_year_and_account() {
    let state = memory_state();
    let seeded = seed_company(&state).await;
    let first = post_ok(&state, &valid("2026-03-15")).await;
    let bank = post_request_json("2026-03-16", 6570, 1930, "50.00", "50.00");
    let second = post_ok(&state, &bank).await;
    let year = seeded.fiscal_year_id;

    let both = format!("/v1/vouchers?series=A&fiscal_year_id={year}");
    let listed = json_of(send(&state, "GET", &both, None).await).await;
    assert_eq!(listed, json!([first, second]));

    let none = json_of(send(&state, "GET", "/v1/vouchers?series=B", None).await).await;
    assert_eq!(none, json!([]));

    let by_account = json_of(send(&state, "GET", "/v1/vouchers?account=3001", None).await).await;
    assert_eq!(by_account, json!([first]));

    let next_year = json!({
        "fiscal_year": {
            "id": uuid::Uuid::new_v4(),
            "start": "2027-01-01",
            "end": "2027-12-31",
            "status": "open",
        },
        "audit": audit_json(json!({"type": "fiscal_year_created", "id": uuid::Uuid::new_v4()})),
    });
    let created = send(&state, "POST", "/v1/fiscal-years", Some(&next_year)).await;
    assert_eq!(created.status(), 201);
    let id = json_of(created).await["id"].as_str().unwrap().to_owned();
    let other = format!("/v1/vouchers?fiscal_year_id={id}");
    let empty = json_of(send(&state, "GET", &other, None).await).await;
    assert_eq!(empty, json!([]));
}

#[tokio::test]
async fn test_get_unknown_voucher_returns_404_not_found_code() {
    let state = memory_state();
    let uri = format!("/v1/vouchers/{}", uuid::Uuid::new_v4());
    let response = send(&state, "GET", &uri, None).await;
    assert_eq!(response.status(), 404);
    assert_eq!(json_of(response).await["code"], "NOT_FOUND");
}

#[tokio::test]
async fn test_post_stored_draft_allocates_next_number_and_removes_draft() {
    let state = memory_state();
    seed_company(&state).await;
    let draft = valid("2026-03-15")["draft"].clone();
    let id = draft["id"].as_str().unwrap().to_owned();
    let audit = audit_json(json!({"type": "draft_created", "id": id}));
    let body = json!({"draft": draft, "audit": audit});
    let saved = send(&state, "PUT", &format!("/v1/drafts/{id}"), Some(&body)).await;
    assert_eq!(saved.status(), 200);

    let post = json!({"posted_by": "script"});
    let uri = format!("/v1/drafts/{id}/post");
    let response = send(&state, "POST", &uri, Some(&post)).await;
    assert_eq!(response.status(), 201);
    let posted = json_of(response).await;
    assert_eq!(posted["number"]["display"], "A1");
    assert_eq!(posted["posted_by"], "script");

    let gone = send(&state, "GET", &format!("/v1/drafts/{id}"), None).await;
    assert_eq!(gone.status(), 404);
}

#[tokio::test]
async fn test_storno_route_posts_reversal_and_sets_back_pointer() {
    let state = memory_state();
    seed_company(&state).await;
    let original = post_ok(&state, &valid("2026-03-15")).await;
    let id = original["id"].as_str().unwrap();
    let body = json!({"date": "2026-03-20", "posted_by": "script"});
    let response = send(
        &state,
        "POST",
        &format!("/v1/vouchers/{id}/storno"),
        Some(&body),
    )
    .await;
    assert_eq!(response.status(), 201);
    let storno = json_of(response).await;
    assert_eq!(storno["number"]["display"], "A2");
    assert_eq!(storno["storno_of"], original["id"]);
    let line = storno["lines"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["account"] == 1510)
        .unwrap();
    assert_eq!(line["credit"], "1000.00");
    assert_eq!(line["debit"], "0.00");

    let fetched = json_of(send(&state, "GET", &format!("/v1/vouchers/{id}"), None).await).await;
    assert_eq!(fetched["stornoed_by"], storno["id"]);
}
