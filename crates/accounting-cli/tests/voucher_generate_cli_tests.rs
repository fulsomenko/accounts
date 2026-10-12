mod common;

use common::{cli, initialized, stdout_of, voucher_ids};

fn draft_ids(locator: &str) -> Vec<String> {
    voucher_ids(&stdout_of(
        cli(locator)
            .args(["voucher", "list", "--status", "draft"])
            .assert()
            .success(),
    ))
}

fn posted_count(locator: &str) -> usize {
    voucher_ids(&stdout_of(
        cli(locator)
            .args(["voucher", "list", "--status", "posted"])
            .assert()
            .success(),
    ))
    .len()
}

#[test]
fn test_cli_voucher_generate_depreciation_creates_drafts() {
    let (_dir, loc) = initialized();

    cli(&loc)
        .args([
            "voucher",
            "generate",
            "depreciation",
            "--cost",
            "12000",
            "--start",
            "2026-01-15",
            "--months",
            "12",
            "--asset-account",
            "1220",
            "--accum-account",
            "1229",
            "--expense-account",
            "7832",
        ])
        .assert()
        .success();

    assert_eq!(draft_ids(&loc).len(), 12);
    assert_eq!(posted_count(&loc), 0);
}

#[test]
fn test_cli_voucher_generate_accrual_creates_two_drafts() {
    let (_dir, loc) = initialized();

    cli(&loc)
        .args([
            "voucher",
            "generate",
            "accrual",
            "--date",
            "2026-03-31",
            "--amount",
            "3000",
            "--result-account",
            "5010",
            "--accrual-account",
            "1710",
            "--reversal-date",
            "2026-04-01",
            "--description",
            "Hyra",
        ])
        .assert()
        .success();

    assert_eq!(draft_ids(&loc).len(), 2);
    assert_eq!(posted_count(&loc), 0);
}
