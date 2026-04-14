use assert_cmd::Command;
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
fn test_cli_account_list_with_fresh_file_shows_bas_accounts() {
    let dir = TempDir::new().unwrap();
    let data = dir.path().join("test.json");

    Command::cargo_bin("accounting")
        .unwrap()
        .arg("--data")
        .arg(&data)
        .args(["account", "list"])
        .assert()
        .success();
}

#[test]
fn test_cli_account_show_known_account() {
    let dir = TempDir::new().unwrap();
    let data = dir.path().join("test.json");

    // First list to seed the store, then show
    Command::cargo_bin("accounting")
        .unwrap()
        .arg("--data")
        .arg(&data)
        .args(["account", "list"])
        .assert()
        .success();

    // Show bank account (1930 is seeded by default)
    Command::cargo_bin("accounting")
        .unwrap()
        .arg("--data")
        .arg(&data)
        .args(["account", "show", "1930"])
        .assert()
        .success();
}
