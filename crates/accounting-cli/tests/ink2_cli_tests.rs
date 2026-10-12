mod common;

use common::*;
use predicates::str::contains;

fn closed_2025() -> (tempfile::TempDir, String) {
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

fn export(loc: &str, out: &std::path::Path, extra: &[&str]) -> assert_cmd::assert::Assert {
    cli(loc)
        .args(["ink2", "export", "--year", "2025", "-o"])
        .arg(out)
        .args(["--postnr", "12345", "--postort", "SKATTSTAD"])
        .args(extra)
        .assert()
}

#[test]
fn test_cli_ink2_export_writes_info_and_blanketter() {
    let (dir, loc) = closed_2025();
    let out = dir.path().join("sru");

    export(&loc, &out, &[]).success().stdout(contains("2025P4"));

    let blanketter = std::fs::read(out.join("BLANKETTER.SRU")).unwrap();
    let text = String::from_utf8(blanketter).unwrap();
    assert!(text.starts_with("#BLANKETT INK2-2025P4\r\n"), "{text}");
    assert!(text.contains("#UPPGIFT 7281 36300\r\n"), "{text}");
    let info = std::fs::read(out.join("INFO.SRU")).unwrap();
    assert!(info.starts_with(b"#DATABESKRIVNING_START\r\n"));
}

#[test]
fn test_cli_ink2_export_adjust_changes_overskott() {
    let (dir, loc) = closed_2025();
    let out = dir.path().join("sru");

    export(&loc, &out, &["--adjust", "7653=200"]).success();

    let text = String::from_utf8(std::fs::read(out.join("BLANKETTER.SRU")).unwrap()).unwrap();
    assert!(text.contains("#UPPGIFT 7653 200\r\n"), "{text}");
    assert!(text.contains("#UPPGIFT 7670 9000\r\n"), "{text}");
}

#[test]
fn test_cli_ink2_export_bad_adjust_syntax_fails() {
    let (dir, loc) = closed_2025();
    let out = dir.path().join("sru");

    export(&loc, &out, &["--adjust", "7653:1200"])
        .failure()
        .stderr(contains("expected FIELD=AMOUNT"));

    assert!(!out.join("BLANKETTER.SRU").exists());
}

#[test]
fn test_cli_ink2_export_open_year_fails_with_hint() {
    let dir = tempfile::TempDir::new().unwrap();
    let loc = books(&dir);
    init_company(&loc, "2025-01-01", "2025-12-31");

    export(&loc, &dir.path().join("sru"), &[])
        .failure()
        .stderr(contains("bokslut close"));
}
