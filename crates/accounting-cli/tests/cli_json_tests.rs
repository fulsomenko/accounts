mod common;

use accounting_api::PostedVoucherDto;
use accounting_cli::Cli;
use clap::CommandFactory;
use common::{cli, envelope, fixture, initialized, Fixture, Setup};
use serde_json::Value;

struct JsonCase {
    path: &'static [&'static str],
    setup: Setup,
    args: fn(&Fixture) -> Vec<String>,
}

fn v(parts: &[&str]) -> Vec<String> {
    parts.iter().map(|s| s.to_string()).collect()
}

fn with(mut base: Vec<String>, extra: Vec<String>) -> Vec<String> {
    base.extend(extra);
    base
}

fn id(opt: &Option<String>) -> String {
    opt.clone().expect("fixture id")
}

fn path_arg(f: &Fixture, name: &str) -> String {
    f.dir.path().join(name).to_string_lossy().into_owned()
}

const LINES: [&str; 4] = ["--line", "1930:d:100", "--line", "2081:c:100"];

fn voucher_args(date: &str) -> Vec<String> {
    with(v(&["--date", date, "--description", "Test"]), v(&LINES))
}

fn ink2_args(f: &Fixture) -> Vec<String> {
    v(&[
        "ink2",
        "export",
        "--year",
        "2026",
        "--postnr",
        "12345",
        "--postort",
        "STAD",
        "-o",
    ])
    .into_iter()
    .chain([path_arg(f, "sru")])
    .collect()
}

fn k2_args(f: &Fixture) -> Vec<String> {
    let mut a = v(&["k2", "render", "--year", "2026", "--styrelse", "Anna"]);
    a.extend(v(&["--verksamhet", &path_arg(f, "verksamhet.txt")]));
    a.extend(v(&["--handelser", &path_arg(f, "handelser.txt")]));
    a.extend(v(&["-o", &path_arg(f, "ar.md")]));
    a
}

fn json_cases() -> Vec<JsonCase> {
    vec![
        JsonCase {
            path: &["settings", "show"],
            setup: Setup::Seeded,
            args: |_| v(&["settings", "show"]),
        },
        JsonCase {
            path: &["settings", "set"],
            setup: Setup::Seeded,
            args: |_| v(&["settings", "set", "--name", "Nytt AB"]),
        },
        JsonCase {
            path: &["audit", "list"],
            setup: Setup::Seeded,
            args: |_| v(&["audit", "list"]),
        },
        JsonCase {
            path: &["init"],
            setup: Setup::Empty,
            args: |_| {
                v(&[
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
            },
        },
        JsonCase {
            path: &["account", "list"],
            setup: Setup::Seeded,
            args: |_| v(&["account", "list"]),
        },
        JsonCase {
            path: &["account", "show"],
            setup: Setup::Seeded,
            args: |_| v(&["account", "show", "1930"]),
        },
        JsonCase {
            path: &["account", "create"],
            setup: Setup::Seeded,
            args: |_| v(&["account", "create", "1009", "Test"]),
        },
        JsonCase {
            path: &["account", "deactivate"],
            setup: Setup::Seeded,
            args: |_| v(&["account", "deactivate", "6110"]),
        },
        JsonCase {
            path: &["voucher", "list"],
            setup: Setup::WithDraft,
            args: |_| v(&["voucher", "list"]),
        },
        JsonCase {
            path: &["voucher", "show"],
            setup: Setup::Seeded,
            args: |f| v(&["voucher", "show", &id(&f.voucher_id)]),
        },
        JsonCase {
            path: &["voucher", "post"],
            setup: Setup::WithDraft,
            args: |f| v(&["voucher", "post", &id(&f.draft_id)]),
        },
        JsonCase {
            path: &["voucher", "create"],
            setup: Setup::Seeded,
            args: |_| with(v(&["voucher", "create"]), voucher_args("2026-03-16")),
        },
        JsonCase {
            path: &["voucher", "storno"],
            setup: Setup::Seeded,
            args: |f| {
                v(&[
                    "voucher",
                    "storno",
                    &id(&f.voucher_id),
                    "--date",
                    "2026-03-20",
                ])
            },
        },
        JsonCase {
            path: &["voucher", "draft", "update"],
            setup: Setup::WithDraft,
            args: |f| {
                with(
                    v(&["voucher", "draft", "update", &id(&f.draft_id)]),
                    voucher_args("2026-03-17"),
                )
            },
        },
        JsonCase {
            path: &["voucher", "draft", "delete"],
            setup: Setup::WithDraft,
            args: |f| v(&["voucher", "draft", "delete", &id(&f.draft_id)]),
        },
        JsonCase {
            path: &["voucher", "generate", "accrual"],
            setup: Setup::Seeded,
            args: |_| {
                v(&[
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
            },
        },
        JsonCase {
            path: &["voucher", "generate", "depreciation"],
            setup: Setup::Seeded,
            args: |_| {
                v(&[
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
            },
        },
        JsonCase {
            path: &["fiscal-year", "create"],
            setup: Setup::Seeded,
            args: |_| {
                v(&[
                    "fiscal-year",
                    "create",
                    "--start",
                    "2027-01-01",
                    "--end",
                    "2027-12-31",
                ])
            },
        },
        JsonCase {
            path: &["fiscal-year", "list"],
            setup: Setup::Seeded,
            args: |_| v(&["fiscal-year", "list"]),
        },
        JsonCase {
            path: &["fiscal-year", "lock"],
            setup: Setup::Seeded,
            args: |_| v(&["fiscal-year", "lock", "--through", "2026-01-31"]),
        },
        JsonCase {
            path: &["bokslut", "close"],
            setup: Setup::Seeded,
            args: |_| v(&["bokslut", "close", "--year", "2026"]),
        },
        JsonCase {
            path: &["report", "saldobalans"],
            setup: Setup::Seeded,
            args: |_| v(&["report", "saldobalans", "--year", "2026"]),
        },
        JsonCase {
            path: &["report", "balansrakning"],
            setup: Setup::Seeded,
            args: |_| v(&["report", "balansrakning", "--date", "2026-12-31"]),
        },
        JsonCase {
            path: &["report", "resultatrakning"],
            setup: Setup::Seeded,
            args: |_| v(&["report", "resultatrakning", "--year", "2026"]),
        },
        JsonCase {
            path: &["report", "huvudbok"],
            setup: Setup::Seeded,
            args: |_| {
                v(&[
                    "report",
                    "huvudbok",
                    "--account",
                    "1510",
                    "--from",
                    "2026-01-01",
                    "--to",
                    "2026-12-31",
                ])
            },
        },
        JsonCase {
            path: &["report", "grundbok"],
            setup: Setup::Seeded,
            args: |_| {
                v(&[
                    "report",
                    "grundbok",
                    "--from",
                    "2026-01-01",
                    "--to",
                    "2026-12-31",
                ])
            },
        },
        JsonCase {
            path: &["report", "verifikationslista"],
            setup: Setup::Seeded,
            args: |_| v(&["report", "verifikationslista", "--year", "2026"]),
        },
        JsonCase {
            path: &["vat", "report"],
            setup: Setup::Seeded,
            args: |_| {
                v(&[
                    "vat",
                    "report",
                    "--start",
                    "2026-01-01",
                    "--end",
                    "2026-03-31",
                ])
            },
        },
        JsonCase {
            path: &["moms", "report"],
            setup: Setup::Seeded,
            args: |_| v(&["moms", "report", "--period", "2026-Q1"]),
        },
        JsonCase {
            path: &["moms", "settle"],
            setup: Setup::Seeded,
            args: |_| v(&["moms", "settle", "--period", "2026-Q1"]),
        },
        JsonCase {
            path: &["sie", "export"],
            setup: Setup::Seeded,
            args: |f| {
                v(&[
                    "sie",
                    "export",
                    "--year",
                    "2026",
                    "-o",
                    &path_arg(f, "x.se"),
                ])
            },
        },
        JsonCase {
            path: &["sie", "import"],
            setup: Setup::WithSieFile,
            args: |f| {
                v(&[
                    "sie",
                    "import",
                    f.sie_file.as_ref().unwrap().to_str().unwrap(),
                ])
            },
        },
        JsonCase {
            path: &["ink2", "export"],
            setup: Setup::ClosedYear,
            args: ink2_args,
        },
        JsonCase {
            path: &["k2", "render"],
            setup: Setup::ClosedYear,
            args: k2_args,
        },
    ]
}

fn leaf_paths(cmd: &clap::Command, prefix: &mut Vec<String>, out: &mut Vec<Vec<String>>) {
    let subs: Vec<_> = cmd
        .get_subcommands()
        .filter(|c| c.get_name() != "help" && !c.is_hide_set())
        .collect();
    if subs.is_empty() {
        out.push(prefix.clone());
    }
    for sub in subs {
        prefix.push(sub.get_name().to_string());
        leaf_paths(sub, prefix, out);
        prefix.pop();
    }
}

fn run_json(f: &Fixture, args: &[String]) -> Value {
    let out = cli(&f.locator).args(args).arg("--json").assert().success();
    envelope(&out.get_output().stdout)
}

#[test]
fn test_every_leaf_command_emits_json_envelope() {
    let mut leaves = Vec::new();
    leaf_paths(&Cli::command(), &mut Vec::new(), &mut leaves);
    let cases = json_cases();
    for leaf in &leaves {
        assert!(
            cases.iter().any(|c| c.path == leaf.as_slice()),
            "no JSON case for {leaf:?}"
        );
    }
    for case in &cases {
        let f = fixture(case.setup);
        let value = run_json(&f, &(case.args)(&f));
        assert_eq!(value["success"], true, "{:?}: {value}", case.path);
        assert_eq!(value["api_version"], "v1", "{:?}", case.path);
        assert!(value.get("data").is_some(), "{:?}: {value}", case.path);
    }
}

#[test]
fn test_account_list_json_contains_1930_with_zero_balance() {
    let (_dir, loc) = initialized();
    let out = cli(&loc)
        .args(["account", "list", "--json"])
        .assert()
        .success();
    let value = envelope(&out.get_output().stdout);
    let row = value["data"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["account"]["number"] == 1930)
        .unwrap();
    assert_eq!(row["balance"], "0.00");
}

fn create_json(loc: &str, extra: &[&str]) -> Value {
    let mut args = vec!["voucher", "create"];
    args.extend(["--date", "2026-03-15", "--description", "T"]);
    args.extend(LINES);
    args.extend(extra);
    args.push("--json");
    let out = cli(loc).args(args).assert().success();
    envelope(&out.get_output().stdout)
}

#[test]
fn test_voucher_create_json_deserializes_into_posted_voucher_dto() {
    let (_dir, loc) = initialized();
    let value = create_json(&loc, &[]);
    let dto: PostedVoucherDto = serde_json::from_value(value["data"].clone()).unwrap();
    assert_eq!(dto.number.seq, 1);
    assert_eq!(dto.number.display, "A1");
}

#[test]
fn test_voucher_create_draft_then_post_numbers_sequentially() {
    let (_dir, loc) = initialized();
    let draft = create_json(&loc, &["--draft"]);
    let draft_id = draft["data"]["id"].as_str().unwrap().to_string();
    let out = cli(&loc)
        .args(["voucher", "post", &draft_id, "--json"])
        .assert()
        .success();
    let first = envelope(&out.get_output().stdout);
    assert_eq!(first["data"]["number"]["seq"], 1);
    let second = create_json(&loc, &[]);
    assert_eq!(second["data"]["number"]["seq"], 2);
    assert_eq!(
        first["data"]["number"]["series"],
        second["data"]["number"]["series"]
    );
    assert_eq!(
        first["data"]["number"]["fiscal_year_id"],
        second["data"]["number"]["fiscal_year_id"]
    );
}

#[test]
fn test_voucher_storno_json_sets_storno_of_and_mirrors_lines() {
    let f = fixture(Setup::Seeded);
    let original = id(&f.voucher_id);
    let args = v(&["voucher", "storno", &original, "--date", "2026-03-20"]);
    let storno = run_json(&f, &args);
    assert_eq!(storno["data"]["storno_of"], original.as_str());
    let shown = run_json(&f, &v(&["voucher", "show", &original]));
    assert_eq!(shown["data"]["kind"], "posted");
    assert_eq!(
        shown["data"]["voucher"]["stornoed_by"],
        storno["data"]["id"]
    );
    let mirrored = shown["data"]["voucher"]["lines"].as_array().unwrap();
    let reversing = storno["data"]["lines"].as_array().unwrap();
    assert!(!mirrored.is_empty());
    assert_eq!(mirrored.len(), reversing.len());
    for (a, b) in mirrored.iter().zip(reversing) {
        assert_eq!(a["debit"], b["credit"]);
        assert_eq!(a["credit"], b["debit"]);
    }
}

#[test]
fn test_voucher_draft_delete_json_reports_deleted_id() {
    let f = fixture(Setup::WithDraft);
    let draft = id(&f.draft_id);
    let value = run_json(&f, &v(&["voucher", "draft", "delete", &draft]));
    assert_eq!(value["data"]["deleted"], draft.as_str());
}

#[test]
fn test_report_saldobalans_json_debits_equal_credits() {
    let f = fixture(Setup::Seeded);
    let value = run_json(&f, &v(&["report", "saldobalans", "--year", "2026"]));
    assert_eq!(value["data"]["total_debit"], value["data"]["total_credit"]);
    assert_ne!(value["data"]["total_debit"], "0.00");
}

#[test]
fn test_report_huvudbok_json_running_balance_ends_at_closing() {
    let f = fixture(Setup::Seeded);
    let args = v(&[
        "report",
        "huvudbok",
        "--account",
        "1510",
        "--from",
        "2026-01-01",
        "--to",
        "2026-12-31",
    ]);
    let value = run_json(&f, &args);
    let rows = value["data"]["rows"].as_array().unwrap();
    assert_eq!(rows.last().unwrap()["balance"], value["data"]["closing"]);
}

#[test]
fn test_moms_report_global_json_matches_x3_document() {
    let f = fixture(Setup::Seeded);
    let value = run_json(&f, &v(&["moms", "report", "--period", "2026-Q1"]));
    assert_eq!(value["data"]["boxes"].as_array().unwrap().len(), 29);
}

#[test]
fn test_sie_export_json_reports_written_file_size() {
    let f = fixture(Setup::Seeded);
    let file = path_arg(&f, "x.se");
    let value = run_json(&f, &v(&["sie", "export", "--year", "2026", "-o", &file]));
    let bytes = value["data"]["files"][0]["bytes"].as_u64().unwrap();
    assert_eq!(bytes, std::fs::metadata(&file).unwrap().len());
}

#[test]
fn test_json_error_envelope_goes_to_stderr_with_code() {
    let (_dir, loc) = initialized();
    let out = cli(&loc)
        .args(["account", "show", "1009", "--json"])
        .assert()
        .code(1);
    let output = out.get_output();
    assert!(output.stdout.is_empty());
    let value = envelope(&output.stderr);
    assert_eq!(value["success"], false);
    assert_eq!(value["error"]["code"], "NOT_FOUND");
}

#[test]
fn test_table_mode_error_is_plain_text() {
    let (_dir, loc) = initialized();
    cli(&loc)
        .args(["account", "show", "1009"])
        .assert()
        .code(1)
        .stderr(predicates::str::starts_with("Error: "));
}

#[test]
fn test_no_fiscal_year_error_maps_to_not_found_with_s2a_text() {
    let (_dir, loc) = initialized();
    let out = cli(&loc)
        .args(["sie", "export", "--year", "2030", "--json"])
        .assert()
        .code(1);
    let value = envelope(&out.get_output().stderr);
    assert_eq!(value["error"]["code"], "NOT_FOUND");
    assert!(value["error"]["message"]
        .as_str()
        .unwrap()
        .contains("no fiscal year ends in 2030"));
}
