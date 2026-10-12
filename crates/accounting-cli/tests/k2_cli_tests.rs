mod common;

use common::*;
use predicates::str::contains;

fn texts(dir: &tempfile::TempDir) -> (std::path::PathBuf, std::path::PathBuf) {
    let verksamhet = dir.path().join("verksamhet.txt");
    let handelser = dir.path().join("handelser.txt");
    std::fs::write(&verksamhet, "Konsultverksamhet.").unwrap();
    std::fs::write(&handelser, "Inga väsentliga händelser.").unwrap();
    (verksamhet, handelser)
}

#[test]
fn test_cli_k2_render_writes_markdown() {
    let (dir, loc) = closed_2025();
    let (verksamhet, handelser) = texts(&dir);
    let out = dir.path().join("ar.md");
    cli(&loc)
        .args([
            "k2",
            "render",
            "--year",
            "2025",
            "--styrelse",
            "Anna Andersson",
        ])
        .arg("--verksamhet")
        .arg(&verksamhet)
        .arg("--handelser")
        .arg(&handelser)
        .arg("-o")
        .arg(&out)
        .assert()
        .success()
        .stdout(contains("ar.md"));
    let md = std::fs::read_to_string(&out).unwrap();
    assert!(md.contains("# Årsredovisning för Exempel AB"));
    assert!(md.contains("36 300"));
    assert!(md.contains("Konsultverksamhet."));
    assert!(md.contains("Anna Andersson"));
}

#[test]
fn test_cli_k2_render_without_styrelse_fails() {
    let (dir, loc) = closed_2025();
    let (verksamhet, handelser) = texts(&dir);
    cli(&loc)
        .args(["k2", "render", "--year", "2025"])
        .arg("--verksamhet")
        .arg(&verksamhet)
        .arg("--handelser")
        .arg(&handelser)
        .assert()
        .failure()
        .stderr(contains("--styrelse"));
}
