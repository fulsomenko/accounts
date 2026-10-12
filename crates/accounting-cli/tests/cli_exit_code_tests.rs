mod common;

use assert_cmd::Command;
use common::{cli, create, draft_simple, first_id, initialized};
use predicates::str::contains;
use tempfile::TempDir;

#[test]
fn test_invalid_date_value_exits_2_without_creating_store() {
    let dir = TempDir::new().unwrap();
    let loc = common::books(&dir);
    cli(&loc)
        .args([
            "report",
            "grundbok",
            "--from",
            "2026-13-01",
            "--to",
            "2026-12-31",
        ])
        .assert()
        .code(2);
    assert!(!dir.path().join("books.sqlite").exists());
}

#[test]
fn test_malformed_line_exits_2() {
    let (_dir, loc) = initialized();
    create(&loc, "2026-03-15", "X", &["1930:x:100", "2081:c:100"], &[]).code(2);
}

#[test]
fn test_malformed_voucher_id_exits_2() {
    let (_dir, loc) = initialized();
    cli(&loc)
        .args(["voucher", "show", "not-a-uuid"])
        .assert()
        .code(2);
}

#[test]
fn test_unknown_subcommand_exits_2() {
    Command::cargo_bin("accounting")
        .unwrap()
        .arg("frobnicate")
        .assert()
        .code(2)
        .stderr(contains("frobnicate"));
}

#[test]
fn test_help_and_version_exit_0() {
    for flag in ["--help", "--version"] {
        Command::cargo_bin("accounting")
            .unwrap()
            .arg(flag)
            .assert()
            .code(0)
            .stdout(contains("accounting"));
    }
}

#[test]
fn test_unbalanced_voucher_exits_1() {
    let (_dir, loc) = initialized();
    create(&loc, "2026-03-15", "X", &["1930:d:100", "2081:c:90"], &[])
        .code(1)
        .stderr(contains("does not balance"));
}

#[test]
fn test_post_outside_any_fiscal_year_exits_1() {
    let (_dir, loc) = initialized();
    create(&loc, "2030-01-01", "X", &["1930:d:100", "2081:c:100"], &[])
        .code(1)
        .stderr(contains("2030-01-01"));
}

#[test]
fn test_storno_of_draft_id_exits_1() {
    let (_dir, loc) = initialized();
    let draft = first_id(&draft_simple(&loc, "2026-03-15", "Utkast", "100"));
    cli(&loc)
        .args(["voucher", "storno", &draft, "--date", "2026-03-16"])
        .assert()
        .code(1)
        .stderr(contains("Error: "));
}

#[test]
fn test_unopenable_store_exits_3() {
    cli("/nonexistent-dir/books.sqlite")
        .args(["account", "list"])
        .assert()
        .code(3);
}

#[test]
fn test_unwritable_export_path_exits_3() {
    let (_dir, loc) = initialized();
    cli(&loc)
        .args([
            "sie",
            "export",
            "--year",
            "2026",
            "--output",
            "/nonexistent-dir/x.se",
        ])
        .assert()
        .code(3)
        .stderr(contains("/nonexistent-dir/x.se"));
}
