mod common;

use assert_cmd::Command;
use common::{cli, first_id, initialized, post_simple, stdout_of};
use predicates::str::contains;
use tempfile::TempDir;

#[test]
fn test_cli_help_exits_successfully() {
    Command::cargo_bin("accounting")
        .unwrap()
        .arg("--help")
        .assert()
        .success();
}

#[test]
fn test_cli_help_hides_legacy_aliases() {
    let out = stdout_of(
        Command::cargo_bin("accounting")
            .unwrap()
            .arg("--help")
            .assert()
            .success(),
    );
    assert!(out.contains("voucher"));
    assert!(!out.contains("journal"));
}

#[test]
fn test_cli_init_then_account_list_shows_bas_2026_accounts() {
    let (_dir, loc) = initialized();
    cli(&loc)
        .args(["account", "list"])
        .assert()
        .success()
        .stdout(contains("1930"));
}

#[test]
fn test_cli_init_twice_fails() {
    let (_dir, loc) = initialized();
    cli(&loc)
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
        .failure();
}

#[test]
fn test_cli_account_show_1930_prints_name_and_zero_balance() {
    let (_dir, loc) = initialized();
    cli(&loc)
        .args(["account", "show", "1930"])
        .assert()
        .success()
        .stdout(contains("1930"))
        .stdout(contains("0.00"));
}

#[test]
fn test_cli_account_create_then_show() {
    let (_dir, loc) = initialized();
    cli(&loc)
        .args(["account", "create", "1009", "Test"])
        .assert()
        .success();
    cli(&loc)
        .args(["account", "show", "1009"])
        .assert()
        .success()
        .stdout(contains("Test"));
}

#[test]
fn test_cli_account_create_out_of_range_fails() {
    let (_dir, loc) = initialized();
    cli(&loc)
        .args(["account", "create", "9999", "X"])
        .assert()
        .failure();
}

#[test]
fn test_cli_account_create_type_flag_warns_and_is_ignored() {
    let (_dir, loc) = initialized();
    cli(&loc)
        .args(["account", "create", "1009", "Test", "-t", "assets"])
        .assert()
        .success()
        .stderr(contains("ignored"));
}

#[test]
fn test_cli_account_deactivate_hides_from_default_list() {
    let (_dir, loc) = initialized();
    cli(&loc)
        .args(["account", "deactivate", "6110"])
        .assert()
        .success();
    let default = stdout_of(cli(&loc).args(["account", "list"]).assert().success());
    let all = stdout_of(
        cli(&loc)
            .args(["account", "list", "--all"])
            .assert()
            .success(),
    );
    assert!(!default.contains("6110"));
    assert!(all.contains("6110"));
}

#[test]
fn test_cli_memory_locator_runs_single_command() {
    cli("memory:").args(["account", "list"]).assert().success();
}

#[test]
fn test_cli_unknown_locator_lists_registered_backends() {
    let dir = TempDir::new().unwrap();
    let json = dir.path().join("books.json");
    cli(&json.to_string_lossy())
        .args(["account", "list"])
        .assert()
        .failure()
        .stderr(contains("no backend for locator"))
        .stderr(contains("sqlite"));
}

fn legacy_invocations(draft_id: &str, posted_id: &str) -> Vec<Vec<String>> {
    let table: Vec<Vec<&str>> = vec![
        vec!["journal", "list"],
        vec!["journal", "list", "--status", "posted"],
        vec!["journal", "show", draft_id],
        vec!["journal", "show", posted_id],
        vec!["journal", "post", draft_id],
        vec![
            "report",
            "trial-balance",
            "--start",
            "2026-01-01",
            "--end",
            "2026-12-31",
        ],
        vec!["report", "balance-sheet", "--date", "2026-12-31"],
        vec![
            "report",
            "income-statement",
            "--start",
            "2026-01-01",
            "--end",
            "2026-12-31",
        ],
        vec![
            "vat",
            "report",
            "--start",
            "2026-01-01",
            "--end",
            "2026-03-31",
        ],
        vec!["account", "list"],
        vec!["account", "show", "1930"],
        vec!["account", "create", "1009", "Test", "-t", "assets"],
    ];
    table
        .into_iter()
        .map(|row| row.into_iter().map(str::to_string).collect())
        .collect()
}

#[test]
fn test_cli_legacy_command_names_still_dispatch() {
    let (_dir, loc) = initialized();
    let created = stdout_of(
        cli(&loc)
            .args([
                "journal",
                "create",
                "--date",
                "2026-03-15",
                "--description",
                "Legacy",
                "--line",
                "1930:d:100",
                "--line",
                "2081:c:100",
                "--by",
                "max",
                "--reference",
                "R1",
                "--draft",
            ])
            .assert()
            .success(),
    );
    let draft_id = first_id(&created);
    let posted_id = first_id(&post_simple(&loc, "2026-03-16", "Posted", "50"));
    for args in legacy_invocations(&draft_id, &posted_id) {
        cli(&loc).args(&args).assert().success();
    }
}

#[test]
fn test_help_matches_snapshot() {
    let out = stdout_of(
        Command::cargo_bin("accounting")
            .unwrap()
            .arg("--help")
            .assert()
            .success(),
    );
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/snapshots/help.txt");
    if std::env::var_os("UPDATE_SNAPSHOTS").is_some() {
        std::fs::write(path, &out).unwrap();
    }
    assert_eq!(out, std::fs::read_to_string(path).unwrap());
}
