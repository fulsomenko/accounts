mod common;

use common::{cli, create, post, stdout_of};
use predicates::str::contains;
use tempfile::TempDir;

fn init_2025() -> (TempDir, String) {
    let dir = TempDir::new().unwrap();
    let loc = common::books(&dir);
    cli(&loc)
        .args([
            "init",
            "--company",
            "Test AB",
            "--org-number",
            "556677-8899",
            "--year-start",
            "2025-01-01",
            "--year-end",
            "2025-12-31",
        ])
        .assert()
        .success();
    (dir, loc)
}

fn create_2026(loc: &str) {
    cli(loc)
        .args([
            "fiscal-year",
            "create",
            "--start",
            "2026-01-01",
            "--end",
            "2026-12-31",
        ])
        .assert()
        .success();
}

#[test]
fn test_cli_fiscal_year_create_and_list_shows_open_year() {
    let (_dir, loc) = init_2025();
    create_2026(&loc);
    let out = stdout_of(cli(&loc).args(["fiscal-year", "list"]).assert().success());
    let rows: Vec<&str> = out.lines().collect();
    assert_eq!(rows.len(), 2, "{out}");
    assert!(rows[0].contains("2025-01-01") && rows[0].contains("Open"));
    assert!(rows[1].contains("2026-01-01") && rows[1].contains("Open"));
}

#[test]
fn test_cli_fiscal_year_create_overlapping_fails() {
    let (_dir, loc) = init_2025();
    cli(&loc)
        .args([
            "fiscal-year",
            "create",
            "--start",
            "2025-06-01",
            "--end",
            "2026-05-31",
        ])
        .assert()
        .failure();
    let out = stdout_of(cli(&loc).args(["fiscal-year", "list"]).assert().success());
    assert_eq!(out.lines().count(), 1, "{out}");
}

#[test]
fn test_cli_fiscal_year_lock_rejects_posting_on_locked_date() {
    let (_dir, loc) = init_2025();
    cli(&loc)
        .args(["fiscal-year", "lock", "--through", "2025-03-31"])
        .assert()
        .success();
    create(
        &loc,
        "2025-03-15",
        "Locked",
        &["1930:d:100", "2081:c:100"],
        &[],
    )
    .failure();
}

#[test]
fn test_cli_bokslut_close_prints_vouchers_and_marks_closed() {
    let (_dir, loc) = init_2025();
    create_2026(&loc);
    post(&loc, "2025-01-02", "IB", &["1930:d:25000", "2081:c:25000"]);
    post(
        &loc,
        "2025-03-01",
        "Sale",
        &["1930:d:12500", "3001:c:10000", "2611:c:2500"],
    );
    post(&loc, "2025-04-01", "Fee", &["6570:d:1200", "1930:c:1200"]);

    cli(&loc)
        .args([
            "--by", "tester", "bokslut", "close", "--year", "2025", "--tax", "1813.00",
        ])
        .assert()
        .success()
        .stdout(contains("Closed fiscal year 2025-01-01..2025-12-31"))
        .stdout(contains("Årets skatt"))
        .stdout(contains("Årets resultat"))
        .stdout(contains("net result 6987.00"));

    let out = stdout_of(cli(&loc).args(["fiscal-year", "list"]).assert().success());
    assert!(out.lines().next().unwrap().contains("Closed"), "{out}");
}

#[test]
fn test_cli_bokslut_close_unknown_year_fails() {
    let (_dir, loc) = init_2025();
    cli(&loc)
        .args(["bokslut", "close", "--year", "2031"])
        .assert()
        .failure()
        .stderr(contains("no fiscal year ends in 2031"));
}
