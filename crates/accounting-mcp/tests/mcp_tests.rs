mod common;

use accounting_api::PostedVoucherDto;
use accounting_service::moms_report;
use common::{
    call, close_year, error_code, error_message, first_year_id, ok, sale_args, seeded, simple_args,
};
use rmcp::model::ErrorCode;
use serde_json::{json, Value};

fn ids(rows: &Value, key: &str) -> Vec<u64> {
    rows.as_array()
        .expect("array")
        .iter()
        .map(|r| r["number"][key].as_u64().expect("number"))
        .collect()
}

#[tokio::test]
async fn test_list_accounts_returns_bas_chart_including_1930() {
    let h = seeded().await;
    let rows = ok(&h, "list_accounts", json!({})).await;
    let numbers: Vec<u64> = rows
        .as_array()
        .expect("array")
        .iter()
        .map(|r| r["account"]["number"].as_u64().expect("number"))
        .collect();
    assert!(numbers.contains(&1930));
    assert!(rows[0]["balance"].is_string());
}

#[tokio::test]
async fn test_record_voucher_returns_seq_1_and_balanced_lines() {
    let h = seeded().await;
    let v = ok(&h, "record_voucher", sale_args("2026-03-15")).await;
    let dto: PostedVoucherDto = serde_json::from_value(v).expect("PostedVoucherDto");
    assert_eq!(dto.number.seq, 1);
    let debit: accounting_domain::Amount = dto.lines.iter().map(|l| l.debit).sum();
    let credit: accounting_domain::Amount = dto.lines.iter().map(|l| l.credit).sum();
    assert_eq!(debit, credit);
    assert!(!debit.is_zero());
}

#[tokio::test]
async fn test_record_voucher_unbalanced_is_invalid_params_and_leaves_no_draft() {
    let h = seeded().await;
    let args = json!({"date": "2026-03-15", "description": "Bad", "lines": [
        {"account": 1930, "debit": "100"}, {"account": 3001, "credit": "90"}]});
    let err = call(&h, "record_voucher", args)
        .await
        .expect_err("unbalanced");
    assert_eq!(error_code(&err), Some(ErrorCode::INVALID_PARAMS));
    assert!(ok(&h, "list_drafts", json!({}))
        .await
        .as_array()
        .expect("array")
        .is_empty());
}

#[tokio::test]
async fn test_create_update_post_draft_flow() {
    let h = seeded().await;
    let draft = ok(&h, "create_draft", simple_args("2026-03-15", "100")).await;
    let id = draft["id"].as_str().expect("id").to_string();
    let mut update = simple_args("2026-03-15", "100");
    update["description"] = json!("Renamed");
    update["draft_id"] = json!(id);
    let updated = ok(&h, "update_draft", update).await;
    assert_eq!(updated["description"], "Renamed");
    ok(&h, "post_draft", json!({"draft_id": id})).await;
    assert!(ok(&h, "list_drafts", json!({}))
        .await
        .as_array()
        .expect("array")
        .is_empty());
    assert_eq!(
        ok(&h, "list_vouchers", json!({}))
            .await
            .as_array()
            .expect("array")
            .len(),
        1
    );
}

#[tokio::test]
async fn test_delete_draft_returns_deleted_id() {
    let h = seeded().await;
    let draft = ok(&h, "create_draft", simple_args("2026-03-15", "100")).await;
    let id = draft["id"].as_str().expect("id");
    let out = ok(&h, "delete_draft", json!({"draft_id": id})).await;
    assert_eq!(out["deleted"], id);
}

#[tokio::test]
async fn test_storno_voucher_links_both_ways() {
    let h = seeded().await;
    let original = ok(&h, "record_voucher", simple_args("2026-03-15", "100")).await;
    let oid = original["id"].as_str().expect("id");
    let storno = ok(
        &h,
        "storno_voucher",
        json!({"voucher_id": oid, "date": "2026-03-16"}),
    )
    .await;
    assert_eq!(storno["storno_of"], oid);
    let again = ok(&h, "get_voucher", json!({"voucher_id": oid})).await;
    assert_eq!(again["stornoed_by"], storno["id"]);
    assert_eq!(storno["lines"][0]["credit"], original["lines"][0]["debit"]);
}

#[tokio::test]
async fn test_storno_of_already_stornoed_voucher_is_invalid_params() {
    let h = seeded().await;
    let original = ok(&h, "record_voucher", simple_args("2026-03-15", "100")).await;
    let args = json!({"voucher_id": original["id"], "date": "2026-03-16"});
    ok(&h, "storno_voucher", args.clone()).await;
    let err = call(&h, "storno_voucher", args)
        .await
        .expect_err("second storno");
    assert_eq!(error_code(&err), Some(ErrorCode::INVALID_PARAMS));
}

#[tokio::test]
async fn test_post_into_locked_period_is_invalid_params() {
    let h = seeded().await;
    ok(&h, "lock_period", json!({"through": "2026-03-31"})).await;
    let err = call(&h, "record_voucher", simple_args("2026-03-15", "100"))
        .await
        .expect_err("locked");
    assert_eq!(error_code(&err), Some(ErrorCode::INVALID_PARAMS));
}

#[tokio::test]
async fn test_close_fiscal_year_without_confirmation_is_invalid_params() {
    let h = seeded().await;
    let args = json!({"fiscal_year_id": first_year_id(&h).await, "confirm_irreversible": false});
    let err = call(&h, "close_fiscal_year", args)
        .await
        .expect_err("unconfirmed");
    assert_eq!(error_code(&err), Some(ErrorCode::INVALID_PARAMS));
}

#[tokio::test]
async fn test_close_fiscal_year_with_confirmation_sets_closed() {
    let h = seeded().await;
    ok(&h, "record_voucher", simple_args("2026-03-15", "100")).await;
    let closed = close_year(&h, &first_year_id(&h).await).await;
    assert_eq!(closed["fiscal_year"]["status"], "closed");
    assert!(closed["net_result"].is_string());
}

#[tokio::test]
async fn test_saldobalans_after_two_vouchers_balances() {
    let h = seeded().await;
    ok(&h, "record_voucher", simple_args("2026-03-15", "100")).await;
    ok(&h, "record_voucher", sale_args("2026-04-15")).await;
    let args = json!({"fiscal_year_id": first_year_id(&h).await});
    let report = ok(&h, "saldobalans", args).await;
    assert_eq!(report["total_debit"], report["total_credit"]);
    assert_ne!(report["total_debit"], "0.00");
}

#[tokio::test]
async fn test_resultatrakning_and_balansrakning_agree_on_arets_resultat() {
    let h = seeded().await;
    ok(&h, "record_voucher", simple_args("2026-03-15", "100")).await;
    let year = first_year_id(&h).await;
    let rr = ok(&h, "resultatrakning", json!({"fiscal_year_id": year})).await;
    let br = ok(&h, "balansrakning", json!({"as_of": "2026-12-31"})).await;
    assert_eq!(rr["arets_resultat"], br["arets_resultat"]);
    assert_eq!(rr["arets_resultat"], "100.00");
}

#[tokio::test]
async fn test_huvudbok_running_balance_matches_get_account_balance() {
    let h = seeded().await;
    ok(&h, "record_voucher", simple_args("2026-03-15", "100")).await;
    ok(&h, "record_voucher", simple_args("2026-03-16", "50")).await;
    let book = ok(
        &h,
        "huvudbok",
        json!({"account": 1930, "from": "2026-01-01", "to": "2026-12-31"}),
    )
    .await;
    let balance = ok(&h, "get_account_balance", json!({"account": 1930})).await;
    assert_eq!(book["closing"], balance["balance"]);
    assert_eq!(book["rows"].as_array().expect("rows").len(), 2);
}

#[tokio::test]
async fn test_grundbok_and_verifikationslista_list_in_number_order() {
    let h = seeded().await;
    for day in ["2026-03-15", "2026-03-16", "2026-03-17"] {
        ok(&h, "record_voucher", simple_args(day, "10")).await;
    }
    let book = ok(
        &h,
        "grundbok",
        json!({"from": "2026-01-01", "to": "2026-12-31"}),
    )
    .await;
    let list = ok(
        &h,
        "verifikationslista",
        json!({"fiscal_year_id": first_year_id(&h).await}),
    )
    .await;
    assert_eq!(ids(&book["vouchers"], "seq"), vec![1, 2, 3]);
    assert_eq!(ids(&list, "seq"), vec![1, 2, 3]);
}

#[tokio::test]
async fn test_list_audit_events_contains_voucher_posted_with_number() {
    let h = seeded().await;
    ok(&h, "record_voucher", simple_args("2026-03-15", "10")).await;
    let events = ok(&h, "list_audit_events", json!({})).await;
    let posted = events
        .as_array()
        .expect("array")
        .iter()
        .find(|e| e["kind"]["type"] == "voucher_posted")
        .expect("voucher_posted event");
    assert_eq!(posted["kind"]["number"]["seq"], 1);
}

#[tokio::test]
async fn test_moms_report_and_settlement_draft() {
    let h = seeded().await;
    ok(&h, "record_voucher", sale_args("2026-03-10")).await;
    let purchase = json!({"date": "2026-03-12", "description": "Purchase", "lines": [
        {"account": 4010, "debit": "400", "vat_code": "in"},
        {"account": 2640, "debit": "100"}, {"account": 1930, "credit": "500"}]});
    ok(&h, "record_voucher", purchase).await;
    let report = ok(&h, "moms_report", json!({"period": "2026-Q1"})).await;
    assert!(report["boxes"].as_array().expect("boxes").len() > 20);
    let draft = ok(
        &h,
        "create_moms_settlement_draft",
        json!({"period": "2026-Q1"}),
    )
    .await;
    let accounts: Vec<u64> = draft["lines"]
        .as_array()
        .expect("lines")
        .iter()
        .map(|l| l["account"].as_u64().expect("account"))
        .collect();
    for expected in [2610, 2640, 2650] {
        assert!(accounts.contains(&expected), "{accounts:?}");
    }
}

#[tokio::test]
async fn test_moms_report_tool_matches_service_document() {
    let h = seeded().await;
    ok(
        &h,
        "record_voucher",
        json!({"date": "2026-03-10", "description": "Purchase", "lines": [
        {"account": 2640, "debit": "200"}, {"account": 1930, "credit": "200"}]}),
    )
    .await;
    let tool = ok(&h, "moms_report", json!({"period": "2026-Q1"})).await;
    let expected = moms_report(h.ctx.as_ref(), "2026-Q1")
        .await
        .expect("report");
    assert_eq!(tool, serde_json::to_value(&expected).expect("json"));
    let box_48 = tool["boxes"]
        .as_array()
        .expect("boxes")
        .iter()
        .find(|b| b["box"] == "48");
    assert_eq!(box_48.expect("box 48")["amount"], "200.00");
}

#[tokio::test]
async fn test_moms_report_invalid_period_is_invalid_params() {
    let h = seeded().await;
    let err = call(&h, "moms_report", json!({"period": "2026-01"}))
        .await
        .expect_err("period");
    assert_eq!(error_code(&err), Some(ErrorCode::INVALID_PARAMS));
    assert!(
        error_message(&err).contains("YYYY-Qn"),
        "{}",
        error_message(&err)
    );
}

#[tokio::test]
async fn test_vat_report_box_48_from_debit_side() {
    let h = seeded().await;
    ok(
        &h,
        "record_voucher",
        json!({"date": "2026-03-10", "description": "Purchase", "lines": [
        {"account": 2640, "debit": "250"}, {"account": 1930, "credit": "250"}]}),
    )
    .await;
    let v = ok(
        &h,
        "vat_report",
        json!({"start": "2026-01-01", "end": "2026-03-31"}),
    )
    .await;
    assert_eq!(v["boxes"]["48"], "250.00");
}

#[tokio::test]
async fn test_invalid_date_param_is_invalid_params_naming_the_field() {
    let h = seeded().await;
    let err = call(&h, "record_voucher", simple_args("15/03/2026", "10"))
        .await
        .expect_err("date");
    assert_eq!(error_code(&err), Some(ErrorCode::INVALID_PARAMS));
    assert!(
        error_message(&err).contains("date"),
        "{}",
        error_message(&err)
    );
}

#[tokio::test]
async fn test_unknown_tool_is_invalid_params() {
    let h = seeded().await;
    let err = call(&h, "journal_entry_of_doom", json!({}))
        .await
        .expect_err("unknown");
    assert_eq!(error_code(&err), Some(ErrorCode::INVALID_PARAMS));
}
