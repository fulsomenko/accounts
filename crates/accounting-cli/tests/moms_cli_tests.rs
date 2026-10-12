mod common;

use common::*;
use predicates::str::contains;
use serde_json::Value;

const GOLDEN: &str = include_str!("golden/moms_2026_q1.txt");

fn seeded() -> (tempfile::TempDir, String) {
    let dir = tempfile::TempDir::new().unwrap();
    let loc = books(&dir);
    init_company(&loc, "2026-01-01", "2026-12-31");
    post(
        &loc,
        "2026-01-10",
        "Aktiekapital inbetalt",
        &["1930:d:25000", "2081:c:25000"],
    );
    post(
        &loc,
        "2026-02-01",
        "Bankavgift",
        &["6570:d:100", "1930:c:100"],
    );
    post(
        &loc,
        "2026-02-10",
        "IT-tjänst Sverige",
        &["6540:d:800:in", "2640:d:200", "1930:c:1000"],
    );
    post(
        &loc,
        "2026-03-15",
        "Konsultarvode",
        &["1510:d:12500", "3001:c:10000:out25", "2610:c:2500"],
    );
    (dir, loc)
}

fn report_json(loc: &str, period: &str) -> Value {
    let out = cli(loc)
        .args(["moms", "report", "--period", period, "--json"])
        .assert()
        .success();
    let envelope: Value = serde_json::from_str(&stdout_of(out)).unwrap();
    assert_eq!(envelope["success"], true);
    envelope["data"].clone()
}

fn box_of<'a>(report: &'a Value, code: &str) -> &'a Value {
    report["boxes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|b| b["box"] == code)
        .unwrap()
}

#[test]
fn test_cli_moms_report_text_matches_golden() {
    let (_dir, loc) = seeded();
    let out = cli(&loc)
        .args(["moms", "report", "--period", "2026-Q1"])
        .assert()
        .success();
    assert_eq!(stdout_of(out), GOLDEN);
}

#[test]
fn test_cli_moms_report_json_has_29_boxes() {
    let (_dir, loc) = seeded();
    let v = report_json(&loc, "2026-Q1");
    assert_eq!(v["boxes"].as_array().unwrap().len(), 29);
    let box_49 = box_of(&v, "49");
    assert_eq!(box_49["amount"], "2300.00");
    assert_eq!(box_49["kronor"], "2300.00");
    assert_eq!(v["reconciliation"]["reconciled"], true);
}

#[test]
fn test_cli_moms_report_wrong_period_form_fails() {
    let (_dir, loc) = seeded();
    cli(&loc)
        .args(["moms", "report", "--period", "2026-01"])
        .assert()
        .failure()
        .stderr(contains("YYYY-Qn"));
}

#[test]
fn test_moms_report_period_before_first_year_is_clipped() {
    let dir = tempfile::TempDir::new().unwrap();
    let loc = books(&dir);
    init_company(&loc, "2026-02-15", "2026-12-31");
    post(
        &loc,
        "2026-03-10",
        "Konsultarvode",
        &["1510:d:12500", "3001:c:10000:out25", "2610:c:2500"],
    );

    let out = cli(&loc)
        .args(["moms", "report", "--period", "2026-Q1"])
        .assert()
        .success();
    let text = stdout_of(out);
    assert_eq!(
        text.lines().next().unwrap(),
        "Momsdeklaration 2026-Q1 (2026-02-15 - 2026-03-31)"
    );
    let v = report_json(&loc, "2026-Q1");
    assert_eq!(v["start"], "2026-02-15");
    assert_eq!(v["end"], "2026-03-31");
    assert_eq!(v["period"], "2026-Q1");
    assert_eq!(box_of(&v, "05")["amount"], "10000.00");
    cli(&loc)
        .args(["moms", "report", "--period", "2025-Q4"])
        .assert()
        .failure();
}

#[test]
fn test_cli_moms_settle_creates_draft_not_posted() {
    let (_dir, loc) = seeded();
    cli(&loc)
        .args(["moms", "settle", "--period", "2026-Q1"])
        .assert()
        .success()
        .stdout(contains("Momsredovisning 2026-01-01..2026-03-31"));
    let listed = stdout_of(
        cli(&loc)
            .args(["voucher", "list", "--status", "posted"])
            .assert()
            .success(),
    );
    assert!(listed.contains("A4"), "{listed}");
    assert!(!listed.contains("A5"), "{listed}");
    assert!(!listed.contains("Momsredovisning"), "{listed}");
    let drafts = stdout_of(
        cli(&loc)
            .args(["voucher", "list", "--status", "draft"])
            .assert()
            .success(),
    );
    assert!(drafts.contains("Momsredovisning"), "{drafts}");
}
