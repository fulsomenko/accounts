use accounting_domain::{OrgNumber, SeriesCode, VatPeriod};
use accounting_mcp::*;
use accounting_service::{
    default_registry, moms_report, open_context, AccountingContext, AccountingOperations,
    InitCompany,
};
use chrono::{Datelike, NaiveDate};
use rmcp::{
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ErrorCode, ErrorData as McpError},
};
use serde_json::Value;
use std::sync::Arc;

type ToolResult = Result<CallToolResult, McpError>;

struct Fixture {
    server: AccountingMcpServer,
    ctx: Arc<AccountingContext>,
    year: i32,
}

impl Fixture {
    fn date(&self, month: u32, day: u32) -> String {
        format!("{}-{:02}-{:02}", self.year, month, day)
    }
}

async fn setup_server() -> Fixture {
    let ctx = open_context("memory:", &default_registry())
        .await
        .unwrap()
        .with_actor("mcp");
    let year = ctx.today().year();
    ctx.initialize(InitCompany {
        name: "Test AB".into(),
        org_number: OrgNumber::parse("556677-8899").unwrap(),
        vat_period: Some(VatPeriod::Quarterly),
        default_series: SeriesCode::new("A").unwrap(),
        first_year_start: NaiveDate::from_ymd_opt(year, 1, 1).unwrap(),
        first_year_end: NaiveDate::from_ymd_opt(year, 12, 31).unwrap(),
    })
    .await
    .unwrap();
    let ctx = Arc::new(ctx);
    Fixture {
        server: AccountingMcpServer::new(ctx.clone()),
        ctx,
        year,
    }
}

fn body(r: CallToolResult) -> Value {
    let text = r.content[0].as_text().expect("text content");
    serde_json::from_str(&text.text).expect("json body")
}

fn ok(r: ToolResult) -> Value {
    body(r.expect("tool call should succeed"))
}

fn line(account: u32, debit: Option<&str>, credit: Option<&str>) -> JournalLineRequest {
    JournalLineRequest {
        account_number: account,
        debit_amount: debit.map(String::from),
        credit_amount: credit.map(String::from),
        description: "line".into(),
    }
}

fn entry(
    date: String,
    lines: Vec<JournalLineRequest>,
    post: Option<bool>,
) -> CreateJournalEntryRequest {
    CreateJournalEntryRequest {
        date,
        description: "Test entry".into(),
        created_by: "alice".into(),
        reference: Some("INV-1".into()),
        lines,
        post,
    }
}

async fn create(f: &Fixture, debit: u32, credit: u32, amount: &str, post: Option<bool>) -> Value {
    let req = entry(
        f.date(1, 1),
        vec![
            line(debit, Some(amount), None),
            line(credit, None, Some(amount)),
        ],
        post,
    );
    ok(f.server.create_journal_entry(Parameters(req)).await)
}

fn code(r: ToolResult) -> ErrorCode {
    r.expect_err("tool call should fail").code
}

fn range(f: &Fixture) -> DateRangeRequest {
    DateRangeRequest {
        start: f.date(1, 1),
        end: f.date(12, 31),
    }
}

fn find<'a>(rows: &'a Value, key: &str, value: u64) -> &'a Value {
    rows.as_array()
        .unwrap()
        .iter()
        .find(|r| r[key].as_u64() == Some(value))
        .unwrap_or_else(|| panic!("no row with {key}={value}"))
}

#[tokio::test]
async fn test_tool_names_are_the_registered_tools() {
    let f = setup_server().await;
    let mut names = f.server.tool_names();
    names.sort();
    let mut expected = vec![
        "balance_sheet",
        "create_account",
        "create_journal_entry",
        "get_account_balance",
        "get_account_transactions",
        "get_journal_entry",
        "income_statement",
        "list_accounts",
        "list_journal_entries",
        "moms_report",
        "post_journal_entry",
        "trial_balance",
        "vat_report",
    ];
    expected.sort();
    assert_eq!(names, expected);
}

#[tokio::test]
async fn test_list_accounts_returns_seeded_chart_with_zero_balances() {
    let f = setup_server().await;
    let rows = ok(f.server.list_accounts().await);
    assert!(!rows.as_array().unwrap().is_empty());
    let bank = find(&rows, "account_number", 1930);
    assert_eq!(bank["balance_sek"], "0.00");
    assert!(bank["account_class"].is_string());
}

#[tokio::test]
async fn test_get_account_balance_unknown_account_is_invalid_params() {
    let f = setup_server().await;
    let r = f
        .server
        .get_account_balance(Parameters(GetAccountBalanceRequest {
            account_number: 1009,
        }))
        .await;
    assert_eq!(code(r), ErrorCode::INVALID_PARAMS);
}

#[tokio::test]
async fn test_get_account_balance_after_post_shows_amount() {
    let f = setup_server().await;
    create(&f, 1930, 2081, "1000", None).await;
    let v = ok(f
        .server
        .get_account_balance(Parameters(GetAccountBalanceRequest {
            account_number: 1930,
        }))
        .await);
    assert_eq!(v["current_balance"], "1000.00");
}

#[tokio::test]
async fn test_get_account_balance_presents_equity_positive() {
    let f = setup_server().await;
    create(&f, 1930, 2081, "500", None).await;
    let v = ok(f
        .server
        .get_account_balance(Parameters(GetAccountBalanceRequest {
            account_number: 2081,
        }))
        .await);
    assert_eq!(v["current_balance"], "500.00");
}

#[tokio::test]
async fn test_get_account_transactions_running_balance_presented() {
    let f = setup_server().await;
    create(&f, 1930, 2081, "500", None).await;
    let rows = ok(f
        .server
        .get_account_transactions(Parameters(AccountTransactionsRequest {
            account_number: 2081,
            start: None,
            end: None,
        }))
        .await);
    assert_eq!(rows[0]["running_balance"], "500.00");
}

#[tokio::test]
async fn test_create_account_returns_derived_class() {
    let f = setup_server().await;
    let req = CreateAccountRequest {
        account_number: 1009,
        name: "Testkonto".into(),
        account_type: None,
    };
    let v = ok(f.server.create_account(Parameters(req)).await);
    assert_eq!(v["account_number"], 1009);
    assert_eq!(v["account_class"], "asset");
}

#[tokio::test]
async fn test_create_journal_entry_posts_by_default_with_actor_from_created_by() {
    let f = setup_server().await;
    let v = create(&f, 1930, 3001, "1000", None).await;
    assert_eq!(v["status"], "posted");
    assert!(v["voucher_number"].is_string());
    let detail = ok(f
        .server
        .get_journal_entry(Parameters(GetJournalEntryRequest {
            journal_id: v["journal_id"].as_str().unwrap().into(),
        }))
        .await);
    assert_eq!(detail["posted_by"], "alice");
}

#[tokio::test]
async fn test_create_journal_entry_post_false_keeps_draft() {
    let f = setup_server().await;
    let v = create(&f, 1930, 3001, "1000", Some(false)).await;
    assert_eq!(v["status"], "draft");
    assert!(v["voucher_number"].is_null());
    let list = ok(f.server.list_journal_entries().await);
    assert_eq!(list.as_array().unwrap().len(), 1);
    assert_eq!(list[0]["status"], "draft");
}

#[tokio::test]
async fn test_create_journal_entry_unbalanced_is_invalid_params_and_leaves_no_draft() {
    let f = setup_server().await;
    let bad = entry(
        f.date(3, 10),
        vec![
            line(1930, Some("1000"), None),
            line(2081, None, Some("900")),
        ],
        None,
    );
    let r = f.server.create_journal_entry(Parameters(bad)).await;
    assert_eq!(code(r), ErrorCode::INVALID_PARAMS);
    let list = ok(f.server.list_journal_entries().await);
    assert!(list.as_array().unwrap().is_empty());
    let good = create(&f, 1930, 2081, "1000", None).await;
    assert!(good["voucher_number"].as_str().unwrap().ends_with('1'));
}

#[tokio::test]
async fn test_post_journal_entry_posts_draft() {
    let f = setup_server().await;
    let draft = create(&f, 1930, 3001, "1000", Some(false)).await;
    let v = ok(f
        .server
        .post_journal_entry(Parameters(PostJournalEntryRequest {
            journal_id: draft["journal_id"].as_str().unwrap().into(),
        }))
        .await);
    assert_eq!(v["status"], "posted");
}

#[tokio::test]
async fn test_get_journal_entry_invalid_uuid_is_invalid_params() {
    let f = setup_server().await;
    let r = f
        .server
        .get_journal_entry(Parameters(GetJournalEntryRequest {
            journal_id: "nope".into(),
        }))
        .await;
    assert_eq!(code(r), ErrorCode::INVALID_PARAMS);
}

#[tokio::test]
async fn test_list_journal_entries_includes_drafts_and_posted_with_status() {
    let f = setup_server().await;
    create(&f, 1930, 3001, "1000", Some(false)).await;
    create(&f, 1930, 3001, "500", None).await;
    let list = ok(f.server.list_journal_entries().await);
    let mut statuses: Vec<&str> = list
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["status"].as_str().unwrap())
        .collect();
    statuses.sort();
    assert_eq!(statuses, vec!["draft", "posted"]);
}

#[tokio::test]
async fn test_get_account_transactions_shows_running_balance() {
    let f = setup_server().await;
    create(&f, 1930, 3001, "1000", None).await;
    create(&f, 1930, 3001, "250", None).await;
    let rows = ok(f
        .server
        .get_account_transactions(Parameters(AccountTransactionsRequest {
            account_number: 1930,
            start: None,
            end: None,
        }))
        .await);
    let rows = rows.as_array().unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[1]["running_balance"], "1250.00");
}

#[tokio::test]
async fn test_trial_balance_totals_balance() {
    let f = setup_server().await;
    create(&f, 1930, 3001, "1000", None).await;
    let v = ok(f.server.trial_balance(Parameters(range(&f))).await);
    assert_eq!(v["total_debits"], v["total_credits"]);
    assert_eq!(v["total_debits"], "1000.00");
}

#[tokio::test]
async fn test_trial_balance_end_in_other_year_is_invalid_params() {
    let f = setup_server().await;
    let req = DateRangeRequest {
        start: f.date(1, 1),
        end: format!("{}-12-31", f.year + 1),
    };
    assert_eq!(
        code(f.server.trial_balance(Parameters(req)).await),
        ErrorCode::INVALID_PARAMS
    );
}

#[tokio::test]
async fn test_balance_sheet_assets_equal_equity_and_liabilities() {
    let f = setup_server().await;
    create(&f, 1930, 3001, "1000", None).await;
    let v = ok(f
        .server
        .balance_sheet(Parameters(BalanceSheetRequest {
            date: f.date(12, 31),
        }))
        .await);
    assert_eq!(v["total_assets"], "1000.00");
    assert_eq!(v["total_assets"], v["total_equity_and_liabilities"]);
}

#[tokio::test]
async fn test_income_statement_profit_is_positive() {
    let f = setup_server().await;
    create(&f, 1930, 3001, "1000", None).await;
    let v = ok(f.server.income_statement(Parameters(range(&f))).await);
    assert_eq!(v["arets_resultat"], "1000.00");
}

#[tokio::test]
async fn test_vat_report_box_48_from_debit_side() {
    let f = setup_server().await;
    create(&f, 2640, 1930, "250", None).await;
    let v = ok(f.server.vat_report(Parameters(range(&f))).await);
    assert_eq!(v["boxes"]["48"], "250.00");
}

#[tokio::test]
async fn test_mcp_moms_report_tool_returns_boxes() {
    let f = setup_server().await;
    create(&f, 2640, 1930, "200", None).await;
    let req = MomsReportRequest {
        period: format!("{}-Q1", f.year),
    };
    let result = f.server.moms_report(Parameters(req)).await.unwrap();
    let text = result.content[0].as_text().unwrap().text.clone();
    let expected = moms_report(f.ctx.as_ref(), &format!("{}-Q1", f.year))
        .await
        .unwrap();
    assert_eq!(text, serde_json::to_string_pretty(&expected).unwrap());
    let v: Value = serde_json::from_str(&text).unwrap();
    let box_48 = v["boxes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|b| b["box"] == "48");
    assert_eq!(box_48.unwrap()["amount"], "200.00");
}

#[tokio::test]
async fn test_mcp_moms_report_invalid_period_is_invalid_params() {
    let f = setup_server().await;
    let req = MomsReportRequest {
        period: format!("{}-01", f.year),
    };
    let err = f.server.moms_report(Parameters(req)).await.unwrap_err();
    assert_eq!(err.code, ErrorCode::INVALID_PARAMS);
    assert!(err.message.contains("YYYY-Qn"), "{}", err.message);
}
