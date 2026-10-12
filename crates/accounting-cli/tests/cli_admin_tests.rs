mod common;

use chrono::{Days, Utc};
use common::{cli, envelope, initialized, post_simple, stdout_of};
use predicates::str::contains;
use serde_json::Value;

fn json_of(locator: &str, args: &[&str]) -> Value {
    let out = cli(locator).args(args).arg("--json").assert().success();
    envelope(&out.get_output().stdout)
}

fn kinds(value: &Value) -> Vec<String> {
    value["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["kind"]["type"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn test_audit_list_shows_posting_and_settings_change_in_order() {
    let (_dir, loc) = initialized();
    post_simple(&loc, "2026-03-15", "Test", "100");
    cli(&loc)
        .args(["settings", "set", "--name", "Nytt AB"])
        .assert()
        .success();
    let value = json_of(&loc, &["audit", "list"]);
    assert_eq!(
        kinds(&value),
        [
            "settings_changed",
            "chart_seeded",
            "fiscal_year_created",
            "draft_created",
            "voucher_posted",
            "settings_changed"
        ]
    );
    let events = value["data"].as_array().unwrap();
    assert_eq!(events[4]["kind"]["number"]["display"], "A1");
    assert!(events.iter().all(|e| e["actor"] == "cli"));
}

#[test]
fn test_settings_show_prints_org_number_and_vat_period() {
    let (_dir, loc) = initialized();
    cli(&loc)
        .args(["settings", "show"])
        .assert()
        .success()
        .stdout(contains("556677-8899"))
        .stdout(contains("quarterly"));
}

#[test]
fn test_settings_set_name_round_trips_and_keeps_lock() {
    let (_dir, loc) = initialized();
    cli(&loc)
        .args(["fiscal-year", "lock", "--through", "2026-03-31"])
        .assert()
        .success();
    cli(&loc)
        .args(["settings", "set", "--name", "Nytt AB"])
        .assert()
        .success();
    let value = json_of(&loc, &["settings", "show"]);
    assert_eq!(value["data"]["name"], "Nytt AB");
    assert_eq!(value["data"]["locked_through"], "2026-03-31");
}

#[test]
fn test_settings_set_vat_period_none_is_momsbefriad() {
    let (_dir, loc) = initialized();
    cli(&loc)
        .args(["settings", "set", "--vat-period", "none"])
        .assert()
        .success();
    let value = json_of(&loc, &["settings", "show"]);
    assert!(value["data"]["vat_period"].is_null());
    cli(&loc)
        .args(["moms", "report", "--period", "2026-Q1"])
        .assert()
        .code(1)
        .stderr(contains("momsbefriad"));
}

#[test]
fn test_settings_set_invalid_org_number_exits_2() {
    let (_dir, loc) = initialized();
    cli(&loc)
        .args(["settings", "set", "--org-number", "556677-8890"])
        .assert()
        .code(2)
        .stderr(contains("556677-8890"))
        .stderr(contains("--org-number"));
}

#[test]
fn test_settings_set_without_flags_exits_2() {
    let (_dir, loc) = initialized();
    cli(&loc)
        .args(["settings", "set"])
        .assert()
        .code(2)
        .stderr(contains("--name"));
}

#[test]
fn test_settings_set_unknown_vat_period_exits_2() {
    let (_dir, loc) = initialized();
    cli(&loc)
        .args(["settings", "set", "--vat-period", "weekly"])
        .assert()
        .code(2)
        .stderr(contains("weekly"))
        .stderr(contains("--vat-period"));
}

#[test]
fn test_audit_list_limit_returns_most_recent_oldest_first() {
    let (_dir, loc) = initialized();
    let all = kinds(&json_of(&loc, &["audit", "list"]));
    let limited = kinds(&json_of(&loc, &["audit", "list", "--limit", "2"]));
    assert_eq!(limited, all[all.len() - 2..]);
}

#[test]
fn test_audit_list_date_range_filters_by_utc_day() {
    let today = Utc::now().date_naive();
    let (_dir, loc) = initialized();
    let total = kinds(&json_of(&loc, &["audit", "list"])).len();
    let day = |d: chrono::NaiveDate| d.to_string();
    let tomorrow = today + Days::new(1);
    let yesterday = today - Days::new(1);
    let count = |args: &[&str]| {
        let mut a = vec!["audit", "list"];
        a.extend_from_slice(args);
        kinds(&json_of(&loc, &a)).len()
    };
    let inside = [(today, today), (tomorrow, tomorrow)]
        .iter()
        .any(|(f, t)| count(&["--from", &day(*f), "--to", &day(*t)]) == total);
    assert!(inside, "no day window returned all {total} events");
    assert_eq!(count(&["--from", &day(tomorrow + Days::new(1))]), 0);
    assert_eq!(count(&["--to", &day(yesterday - Days::new(1))]), 0);
    assert_eq!(count(&["--to", &day(yesterday)]), 0);
}

#[test]
fn test_audit_list_table_prints_one_line_per_event() {
    let (_dir, loc) = initialized();
    let out = stdout_of(cli(&loc).args(["audit", "list"]).assert().success());
    assert_eq!(out.lines().count(), 3, "{out}");
    assert!(out.contains(" cli: "), "{out}");
}
