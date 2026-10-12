#![cfg(feature = "test-helpers")]

use accounting_server::state::AppState;
use accounting_server::test_helpers::{json_of, memory_state, seed_company, send};
use serde_json::{json, Value};
use uuid::Uuid;

async fn post(state: &AppState, body: Value) {
    let response = send(state, "POST", "/v1/vouchers", Some(&body)).await;
    assert_eq!(response.status(), 201);
}

fn line(account: u16, debit: &str, credit: &str) -> Value {
    json!({"account": account, "debit": debit, "credit": credit})
}

fn voucher(date: &str, series: &str, lines: Vec<Value>) -> Value {
    json!({
        "draft": {
            "id": Uuid::new_v4(),
            "series": series,
            "date": date,
            "description": "Worked example",
            "lines": lines,
            "underlag": [],
            "created_at": "2026-01-01T00:00:00Z",
            "storno_of": null,
        },
        "meta": {"posted_by": "test"},
    })
}

async fn worked_example() -> (AppState, Uuid) {
    let state = memory_state();
    let seeded = seed_company(&state).await;
    let mut sale = line(3001, "0.00", "10000.00");
    sale["vat_code"] = json!("out25");
    let vouchers = [
        voucher(
            "2026-01-10",
            "A",
            vec![
                line(1930, "25000.00", "0.00"),
                line(2081, "0.00", "25000.00"),
            ],
        ),
        voucher(
            "2026-02-01",
            "A",
            vec![line(6570, "100.00", "0.00"), line(1930, "0.00", "100.00")],
        ),
        voucher(
            "2026-03-15",
            "A",
            vec![
                line(1510, "12500.00", "0.00"),
                sale,
                line(2610, "0.00", "2500.00"),
            ],
        ),
        voucher(
            "2026-04-15",
            "A",
            vec![
                line(1930, "12500.00", "0.00"),
                line(1510, "0.00", "12500.00"),
            ],
        ),
    ];
    for body in vouchers {
        post(&state, body).await;
    }
    (state, seeded.fiscal_year_id)
}

async fn get(state: &AppState, uri: &str) -> Value {
    let response = send(state, "GET", uri, None).await;
    assert_eq!(response.status(), 200, "{uri}");
    json_of(response).await
}

#[tokio::test]
async fn test_balances_route_matches_saldobalans_closing() {
    let (state, year) = worked_example().await;
    let balances = get(&state, "/v1/reports/balances?as_of=2026-12-31").await;
    let saldo = get(
        &state,
        &format!("/v1/reports/saldobalans?fiscal_year_id={year}"),
    )
    .await;
    for row in saldo["rows"].as_array().unwrap() {
        if row["closing"] == "0.00" {
            continue;
        }
        let found = balances["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|b| b["account"] == row["account"])
            .unwrap();
        assert_eq!(found["balance"], row["closing"], "{}", row["account"]);
    }
}

#[tokio::test]
async fn test_saldobalans_route_totals_balance() {
    let (state, year) = worked_example().await;
    let saldo = get(
        &state,
        &format!("/v1/reports/saldobalans?fiscal_year_id={year}"),
    )
    .await;
    assert_eq!(saldo["total_debit"], saldo["total_credit"]);
}

#[tokio::test]
async fn test_balansrakning_route_assets_equal_equity_plus_liabilities() {
    let (state, _) = worked_example().await;
    let bs = get(&state, "/v1/reports/balansrakning?as_of=2026-12-31").await;
    assert_eq!(bs["total_assets"], "37400.00");
    let sum = |key: &str| -> f64 { bs[key].as_str().unwrap().parse().unwrap() };
    assert_eq!(
        sum("total_assets"),
        sum("total_equity") + sum("total_liabilities")
    );
}

#[tokio::test]
async fn test_resultatrakning_route_arets_resultat_matches_balansrakning() {
    let (state, year) = worked_example().await;
    let rr = get(
        &state,
        &format!("/v1/reports/resultatrakning?fiscal_year_id={year}"),
    )
    .await;
    let bs = get(&state, "/v1/reports/balansrakning?as_of=2026-12-31").await;
    assert_eq!(rr["arets_resultat"], "9900.00");
    assert_eq!(rr["arets_resultat"], bs["arets_resultat"]);
}

#[tokio::test]
async fn test_huvudbok_route_last_row_balance_equals_closing() {
    let (state, _) = worked_example().await;
    let uri = "/v1/reports/huvudbok?account=1930&from=2026-01-01&to=2026-12-31";
    let book = get(&state, uri).await;
    let rows = book["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 3);
    assert_eq!(rows.last().unwrap()["balance"], book["closing"]);
    assert_eq!(book["closing"], "37400.00");
}

#[tokio::test]
async fn test_grundbok_route_lists_vouchers_in_order() {
    let (state, _) = worked_example().await;
    let book = get(&state, "/v1/reports/grundbok?from=2026-01-01&to=2026-12-31").await;
    let displays: Vec<&str> = book["vouchers"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["number"]["display"].as_str().unwrap())
        .collect();
    assert_eq!(displays, ["A1", "A2", "A3", "A4"]);
}

#[tokio::test]
async fn test_verifikationslista_route_filters_series() {
    let (state, year) = worked_example().await;
    let extra = |date: &str| {
        voucher(
            date,
            "B",
            vec![line(1930, "10.00", "0.00"), line(3001, "0.00", "10.00")],
        )
    };
    post(&state, extra("2026-05-01")).await;
    post(&state, extra("2026-05-02")).await;
    let base = format!("/v1/reports/verifikationslista?fiscal_year_id={year}");
    let only_b = get(&state, &format!("{base}&series=B")).await;
    let displays = |v: &Value| -> Vec<String> {
        v.as_array()
            .unwrap()
            .iter()
            .map(|x| x["number"]["display"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(displays(&only_b), ["B1", "B2"]);
    assert_eq!(get(&state, &base).await.as_array().unwrap().len(), 6);
}

#[tokio::test]
async fn test_momsdeklaration_route_reconciled_on_worked_example() {
    let (state, _) = worked_example().await;
    let moms = get(
        &state,
        "/v1/reports/momsdeklaration?from=2026-01-01&to=2026-03-31",
    )
    .await;
    assert_eq!(moms["reconciled"], true);
    assert_eq!(moms["box_49"], "2500.00");
}

#[tokio::test]
async fn test_report_route_missing_query_param_returns_validation_failed() {
    let state = memory_state();
    let response = send(&state, "GET", "/v1/reports/saldobalans", None).await;
    assert_eq!(response.status(), 422);
    assert_eq!(json_of(response).await["code"], "VALIDATION_FAILED");
}
