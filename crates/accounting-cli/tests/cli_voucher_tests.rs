mod common;

use common::{
    cli, create, draft_simple, first_id, initialized, post, post_simple, stdout_of, voucher_ids,
};
use predicates::str::contains;

const BANK_IN: [&str; 2] = ["1930:d:1000", "2081:c:1000"];

#[test]
fn test_cli_voucher_create_posts_with_number_a1() {
    let (_dir, loc) = initialized();
    create(&loc, "2026-03-15", "First", &BANK_IN, &[])
        .success()
        .stdout(contains("A1"));
}

#[test]
fn test_cli_voucher_create_draft_does_not_move_balance() {
    let (_dir, loc) = initialized();
    draft_simple(&loc, "2026-03-15", "Draft only", "1000");
    cli(&loc)
        .args(["account", "show", "1930"])
        .assert()
        .success()
        .stdout(contains("0.00"));
}

#[test]
fn test_cli_voucher_create_unbalanced_fails_and_leaves_no_draft_and_no_gap() {
    let (_dir, loc) = initialized();
    create(
        &loc,
        "2026-03-15",
        "Skew",
        &["1930:d:1000", "2081:c:900"],
        &[],
    )
    .failure();
    let drafts = stdout_of(
        cli(&loc)
            .args(["voucher", "list", "--status", "draft"])
            .assert()
            .success(),
    );
    assert!(!drafts.contains("Skew"));
    create(&loc, "2026-03-16", "Fine", &BANK_IN, &[])
        .success()
        .stdout(contains("A1"));
}

#[test]
fn test_cli_voucher_post_draft() {
    let (_dir, loc) = initialized();
    let id = first_id(&draft_simple(&loc, "2026-03-15", "To post", "1000"));
    cli(&loc)
        .args(["voucher", "post", &id])
        .assert()
        .success()
        .stdout(contains("A1"));
}

#[test]
fn test_cli_voucher_storno_creates_reversing_voucher() {
    let (_dir, loc) = initialized();
    let id = first_id(&post_simple(&loc, "2026-03-15", "Oops", "1000"));
    cli(&loc)
        .args(["voucher", "storno", &id, "--date", "2026-03-20"])
        .assert()
        .success()
        .stdout(contains("A2"));
    cli(&loc)
        .args(["account", "show", "1930"])
        .assert()
        .success()
        .stdout(contains("0.00"));
}

#[test]
fn test_cli_voucher_list_status_draft_shows_only_drafts() {
    let (_dir, loc) = initialized();
    draft_simple(&loc, "2026-03-15", "Only a draft", "10");
    post_simple(&loc, "2026-03-16", "Already posted", "20");
    let drafts = stdout_of(
        cli(&loc)
            .args(["voucher", "list", "--status", "draft"])
            .assert()
            .success(),
    );
    assert!(drafts.contains("Only a draft"));
    assert!(!drafts.contains("Already posted"));
    let posted = stdout_of(
        cli(&loc)
            .args(["voucher", "list", "--status", "posted"])
            .assert()
            .success(),
    );
    assert!(posted.contains("Already posted"));
    assert!(!posted.contains("Only a draft"));
}

#[test]
fn test_cli_voucher_list_status_reversed_alias_shows_storno_pair() {
    let (_dir, loc) = initialized();
    let id = first_id(&post_simple(&loc, "2026-03-15", "Original", "10"));
    post_simple(&loc, "2026-03-16", "Untouched", "20");
    cli(&loc)
        .args(["voucher", "storno", &id, "--date", "2026-03-20"])
        .assert()
        .success();
    let out = stdout_of(
        cli(&loc)
            .args(["voucher", "list", "--status", "reversed"])
            .assert()
            .success(),
    );
    assert!(out.contains("Original"));
    assert!(out.contains("Storno av"));
    assert!(!out.contains("Untouched"));
}

#[test]
fn test_cli_voucher_show_draft_and_posted() {
    let (_dir, loc) = initialized();
    let draft = first_id(&draft_simple(&loc, "2026-03-15", "Shown draft", "10"));
    let posted = first_id(&post_simple(&loc, "2026-03-16", "Shown posted", "20"));
    cli(&loc)
        .args(["voucher", "show", &draft])
        .assert()
        .success()
        .stdout(contains("Shown draft"));
    cli(&loc)
        .args(["voucher", "show", &posted])
        .assert()
        .success()
        .stdout(contains("Shown posted"))
        .stdout(contains("A1"));
}

#[test]
fn test_cli_voucher_draft_update_and_delete() {
    let (_dir, loc) = initialized();
    let id = first_id(&draft_simple(&loc, "2026-03-15", "Before", "10"));
    cli(&loc)
        .args([
            "voucher",
            "draft",
            "update",
            &id,
            "--date",
            "2026-03-18",
            "--description",
            "After",
            "--line",
            "1930:d:30",
            "--line",
            "2081:c:30",
        ])
        .assert()
        .success();
    cli(&loc)
        .args(["voucher", "show", &id])
        .assert()
        .success()
        .stdout(contains("After"));
    cli(&loc)
        .args(["voucher", "draft", "delete", &id])
        .assert()
        .success();
    cli(&loc).args(["voucher", "show", &id]).assert().failure();
}

#[test]
fn test_cli_voucher_create_unknown_side_fails() {
    let (_dir, loc) = initialized();
    create(
        &loc,
        "2026-03-15",
        "Bad",
        &["1930:x:100", "2081:c:100"],
        &[],
    )
    .failure()
    .stderr(contains("Unknown side"));
}

#[test]
fn test_cli_voucher_create_line_with_vat_code_reaches_moms_box_05() {
    let (_dir, loc) = initialized();
    post(
        &loc,
        "2026-03-10",
        "Sale",
        &["1510:d:12500", "3001:c:10000:out25", "2610:c:2500"],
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
    let line = out.lines().find(|l| l.contains("05")).unwrap();
    assert!(line.contains("10000.00"), "{out}");
}

#[test]
fn test_cli_voucher_create_unknown_vat_code_fails() {
    let (_dir, loc) = initialized();
    create(
        &loc,
        "2026-03-15",
        "Bad code",
        &["1930:d:100", "3001:c:100:out99"],
        &[],
    )
    .failure()
    .stderr(contains("out99"));
}

#[test]
fn test_cli_journal_create_with_by_records_actor() {
    let (_dir, loc) = initialized();
    let out = stdout_of(
        cli(&loc)
            .args([
                "journal",
                "create",
                "--date",
                "2026-03-15",
                "--description",
                "By max",
                "--line",
                "1930:d:100",
                "--line",
                "2081:c:100",
                "--by",
                "max",
            ])
            .assert()
            .success(),
    );
    let id = voucher_ids(&out).remove(0);
    cli(&loc)
        .args(["voucher", "show", &id])
        .assert()
        .success()
        .stdout(contains("max"));
}
