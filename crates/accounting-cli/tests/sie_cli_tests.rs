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
