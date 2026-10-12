mod common;

use common::{cli, create, initialized, post, post_simple, stdout_of};

fn report(loc: &str, args: &[&str]) -> String {
    stdout_of(cli(loc).arg("report").args(args).assert().success())
}

fn amounts_of(out: &str, label: &str) -> Vec<String> {
    let line = out
        .lines()
        .find(|l| l.contains(label))
        .unwrap_or_else(|| panic!("no '{label}' line in:\n{out}"));
    line.split_whitespace()
        .rev()
        .take(2)
        .map(str::to_string)
        .collect()
}

#[test]
fn test_cli_report_saldobalans_lists_posted_accounts_and_balances() {
    let (_dir, loc) = initialized();
    post_simple(&loc, "2026-03-15", "Deposit", "1000");
    let out = report(&loc, &["saldobalans", "--year", "2026"]);
    assert!(out.contains("1930"));
    let totals = amounts_of(&out, "TOTALS");
    assert_eq!(totals[0], totals[1]);
    assert_eq!(totals[0], "1000.00");
}

#[test]
fn test_cli_report_resultatrakning_profit_is_positive() {
    let (_dir, loc) = initialized();
    post(&loc, "2026-03-15", "Sale", &["1930:d:1000", "3001:c:1000"]);
    let out = report(&loc, &["resultatrakning", "--year", "2026"]);
    let result = out.lines().find(|l| l.contains("Årets resultat")).unwrap();
    assert!(result.contains("1000.00"));
    assert!(!result.contains("-1000.00"));
}

#[test]
fn test_cli_report_balansrakning_assets_equal_equity_and_liabilities() {
    let (_dir, loc) = initialized();
    post(&loc, "2026-03-15", "Sale", &["1930:d:1000", "3001:c:1000"]);
    let out = report(&loc, &["balansrakning", "--date", "2026-12-31"]);
    let assets = amounts_of(&out, "Summa tillgångar");
    let other = amounts_of(&out, "Summa eget kapital och skulder");
    assert_eq!(assets[0], "1000.00");
    assert_eq!(assets[0], other[0]);
}

#[test]
fn test_cli_report_huvudbok_shows_running_balance() {
    let (_dir, loc) = initialized();
    post_simple(&loc, "2026-03-15", "First", "1000");
    post_simple(&loc, "2026-03-16", "Second", "500");
    let out = report(
        &loc,
        &[
            "huvudbok",
            "--account",
            "1930",
            "--from",
            "2026-01-01",
            "--to",
            "2026-12-31",
        ],
    );
    assert!(out.contains("1000.00"));
    assert!(out.contains("1500.00"));
}

#[test]
fn test_cli_report_huvudbok_presents_equity_balances_positive() {
    let (_dir, loc) = initialized();
    post(
        &loc,
        "2026-03-15",
        "Capital",
        &["1930:d:1000", "2081:c:1000"],
    );
    let out = report(
        &loc,
        &[
            "huvudbok",
            "--account",
            "2081",
            "--from",
            "2026-01-01",
            "--to",
            "2026-12-31",
        ],
    );
    let closing = out.lines().find(|l| l.contains("Utgående")).unwrap();
    assert!(closing.contains("1000.00"));
    assert!(!closing.contains("-1000.00"));
}

#[test]
fn test_cli_report_grundbok_lists_vouchers_in_registration_order() {
    let (_dir, loc) = initialized();
    post_simple(&loc, "2026-03-20", "Later date first", "10");
    post_simple(&loc, "2026-03-10", "Earlier date second", "20");
    let out = report(
        &loc,
        &["grundbok", "--from", "2026-03-01", "--to", "2026-03-31"],
    );
    let a1 = out.find("A1").unwrap();
    let a2 = out.find("A2").unwrap();
    assert!(a1 < a2);
    assert!(out.find("Later date first").unwrap() < out.find("Earlier date second").unwrap());
}

#[test]
fn test_cli_report_verifikationslista_filters_series() {
    let (_dir, loc) = initialized();
    post_simple(&loc, "2026-03-15", "In series A", "10");
    create(
        &loc,
        "2026-03-16",
        "In series B",
        &["1930:d:20", "2081:c:20"],
        &["--series", "B"],
    )
    .success();
    let out = report(
        &loc,
        &["verifikationslista", "--year", "2026", "--series", "B"],
    );
    assert!(out.contains("In series B"));
    assert!(!out.contains("In series A"));
}

#[test]
fn test_cli_report_trial_balance_end_in_other_year_fails() {
    let (_dir, loc) = initialized();
    cli(&loc)
        .args([
            "report",
            "trial-balance",
            "--start",
            "2026-01-01",
            "--end",
            "2027-01-31",
        ])
        .assert()
        .failure();
}

#[test]
fn test_cli_vat_report_box_48_from_debit_side() {
    let (_dir, loc) = initialized();
    post(
        &loc,
        "2026-03-15",
        "Input vat",
        &["2640:d:250", "1930:c:250"],
    );
    let out = stdout_of(
        cli(&loc)
            .args([
                "vat",
                "report",
                "--start",
                "2026-01-01",
                "--end",
                "2026-03-31",
            ])
            .assert()
            .success(),
    );
    let line = out.lines().find(|l| l.contains("48")).unwrap();
    assert!(line.contains("250.00"), "{out}");
}
