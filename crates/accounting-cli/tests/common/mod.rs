#![allow(dead_code)]

use assert_cmd::Command;
use tempfile::TempDir;

pub fn books(dir: &TempDir) -> String {
    dir.path()
        .join("books.sqlite")
        .to_string_lossy()
        .into_owned()
}

pub fn cli(locator: &str) -> Command {
    let mut cmd = Command::cargo_bin("accounting").unwrap();
    cmd.arg("--data").arg(locator);
    cmd
}

pub fn init(locator: &str) {
    cli(locator)
        .args([
            "init",
            "--company",
            "Test AB",
            "--org-number",
            "556677-8899",
            "--year-start",
            "2026-01-01",
            "--year-end",
            "2026-12-31",
        ])
        .assert()
        .success();
}

pub fn initialized() -> (TempDir, String) {
    let dir = TempDir::new().unwrap();
    let locator = books(&dir);
    init(&locator);
    (dir, locator)
}

pub fn stdout_of(assert: assert_cmd::assert::Assert) -> String {
    String::from_utf8(assert.get_output().stdout.clone()).unwrap()
}

pub fn create(
    locator: &str,
    date: &str,
    description: &str,
    lines: &[&str],
    extra: &[&str],
) -> assert_cmd::assert::Assert {
    let mut cmd = cli(locator);
    cmd.args([
        "voucher",
        "create",
        "--date",
        date,
        "--description",
        description,
    ]);
    for line in lines {
        cmd.args(["--line", line]);
    }
    cmd.args(extra);
    cmd.assert()
}

pub fn post(locator: &str, date: &str, description: &str, lines: &[&str]) -> String {
    stdout_of(create(locator, date, description, lines, &[]).success())
}

pub fn post_simple(locator: &str, date: &str, description: &str, amount: &str) -> String {
    let debit = format!("1930:d:{amount}");
    let credit = format!("2081:c:{amount}");
    post(locator, date, description, &[&debit, &credit])
}

pub fn draft_simple(locator: &str, date: &str, description: &str, amount: &str) -> String {
    let debit = format!("1930:d:{amount}");
    let credit = format!("2081:c:{amount}");
    stdout_of(create(locator, date, description, &[&debit, &credit], &["--draft"]).success())
}

pub fn voucher_ids(stdout: &str) -> Vec<String> {
    stdout
        .split(|c: char| !(c.is_ascii_hexdigit() || c == '-'))
        .filter(|t| uuid::Uuid::parse_str(t).is_ok())
        .map(str::to_string)
        .collect()
}

pub fn first_id(stdout: &str) -> String {
    voucher_ids(stdout)
        .into_iter()
        .next()
        .expect("no voucher id in output")
}

pub fn init_company(locator: &str, year_start: &str, year_end: &str) {
    cli(locator)
        .args([
            "init",
            "--company",
            "Exempel AB",
            "--org-number",
            "556677-8899",
            "--year-start",
            year_start,
            "--year-end",
            year_end,
            "--vat-period",
            "quarterly",
        ])
        .assert()
        .success();
}

pub fn closed_2025() -> (tempfile::TempDir, String) {
    let dir = tempfile::TempDir::new().unwrap();
    let loc = books(&dir);
    init_company(&loc, "2025-01-01", "2025-12-31");
    post(
        &loc,
        "2025-01-10",
        "Aktiekapital inbetalt",
        &["1930:d:25000", "2081:c:25000"],
    );
    post(
        &loc,
        "2025-03-01",
        "Fakturering",
        &["1930:d:12500", "3001:c:10000", "2611:c:2500"],
    );
    post(
        &loc,
        "2025-04-01",
        "Bankavgift",
        &["6570:d:1200", "1930:c:1200"],
    );
    cli(&loc)
        .args(["bokslut", "close", "--year", "2025", "--tax", "1813.00"])
        .assert()
        .success();
    (dir, loc)
}
