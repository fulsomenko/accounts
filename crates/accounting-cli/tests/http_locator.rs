use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn test_cli_with_unreachable_url_reports_storage_unavailable() {
    Command::cargo_bin("accounting")
        .unwrap()
        .args(["--data", "http://127.0.0.1:1", "account", "list"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("Storage unavailable"))
        .stderr(predicate::str::contains("no backend for locator").not());
}
