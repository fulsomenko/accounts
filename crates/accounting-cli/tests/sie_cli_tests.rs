mod common;

use common::*;
use predicates::str::contains;

#[test]
fn test_cli_sie_export_writes_cp437_file() {
    let (dir, loc) = initialized();
    post(
        &loc,
        "2026-01-10",
        "Aktiekapital inbetalt",
        &["1930:d:25000", "2081:c:25000"],
    );
    let out = dir.path().join("out.se");

    cli(&loc)
        .args(["sie", "export", "--year", "2026", "-o"])
        .arg(&out)
        .assert()
        .success();

    let bytes = std::fs::read(&out).unwrap();
    assert!(bytes.starts_with(b"#FLAGGA 0\n#PROGRAM \"accounting\" "));
    assert!(bytes.windows(12).any(|w| w == b"#FORMAT PC8\n"));
    assert!(bytes.contains(&0x94));
    let needle = b"#VER A 1 20260110 \"Aktiekapital inbetalt\"";
    assert!(bytes.windows(needle.len()).any(|w| w == needle));
}

#[test]
fn test_cli_sie_export_unknown_year_fails_with_message() {
    let (dir, loc) = initialized();
    let out = dir.path().join("out.se");

    cli(&loc)
        .args(["sie", "export", "--year", "1999", "-o"])
        .arg(&out)
        .assert()
        .failure()
        .stderr(contains("1999"));

    assert!(!out.exists());
}

fn two_vouchers_by_max(locator: &str) {
    create(
        locator,
        "2026-01-10",
        "Aktiekapital inbetalt",
        &["1930:d:25000", "2081:c:25000"],
        &["--by", "max"],
    )
    .success();
    create(
        locator,
        "2026-02-01",
        "Bankavgift",
        &["6570:d:100", "1930:c:100"],
        &["--by", "max"],
    )
    .success();
}

fn export_to(locator: &str, path: &std::path::Path) {
    cli(locator)
        .args(["sie", "export", "--year", "2026", "-o"])
        .arg(path)
        .assert()
        .success();
}

#[test]
fn test_cli_sie_import_then_export_roundtrips() {
    let (dir, first) = initialized();
    two_vouchers_by_max(&first);
    let one = dir.path().join("one.se");
    export_to(&first, &one);
    let other = tempfile::TempDir::new().unwrap();
    let second = books(&other);
    init(&second);

    cli(&second)
        .args(["sie", "import"])
        .arg(&one)
        .assert()
        .success()
        .stdout(contains("Imported 2 posted vouchers (A1-A2)"));

    let two = other.path().join("two.se");
    export_to(&second, &two);
    assert_eq!(std::fs::read(&one).unwrap(), std::fs::read(&two).unwrap());
}

#[test]
fn test_cli_sie_import_twice_reports_gap_error() {
    let (dir, first) = initialized();
    two_vouchers_by_max(&first);
    let one = dir.path().join("one.se");
    export_to(&first, &one);
    let other = tempfile::TempDir::new().unwrap();
    let second = books(&other);
    init(&second);
    cli(&second)
        .args(["sie", "import"])
        .arg(&one)
        .assert()
        .success();

    cli(&second)
        .args(["sie", "import"])
        .arg(&one)
        .assert()
        .failure()
        .stderr(contains("continues at 3"));

    let listing = stdout_of(cli(&second).args(["voucher", "list"]).assert().success());
    assert!(listing.contains("A1") && listing.contains("A2"));
    assert!(!listing.contains("A3"));
}
