mod common;

use common::{call, fixture, harness, CallCase, Fixture, Setup};
use serde_json::{json, Value};
use std::collections::BTreeSet;

const MCP_TOOLS_MD: &str = include_str!("../../../docs/mcp-tools.md");

fn documented_tools() -> BTreeSet<String> {
    let body = MCP_TOOLS_MD
        .split("<!-- mcp-tools:start -->")
        .nth(1)
        .and_then(|rest| rest.split("<!-- mcp-tools:end -->").next())
        .expect("docs/mcp-tools.md has the mcp-tools block");
    body.lines()
        .filter(|l| l.starts_with("| `"))
        .filter_map(|l| l.split('`').nth(1))
        .map(String::from)
        .collect()
}

async fn registered_tools() -> Vec<rmcp::model::Tool> {
    let h = harness().await;
    h.client.list_all_tools().await.expect("list tools")
}

#[tokio::test]
async fn test_documented_tool_list_matches_registered_tools() {
    let registered: BTreeSet<String> = registered_tools()
        .await
        .into_iter()
        .map(|t| t.name.to_string())
        .collect();
    assert_eq!(documented_tools(), registered);
}

#[tokio::test]
async fn test_every_tool_param_has_a_description() {
    for tool in registered_tools().await {
        let schema = Value::Object((*tool.input_schema).clone());
        let Some(props) = schema["properties"].as_object() else {
            continue;
        };
        for (name, prop) in props {
            let text = prop["description"].as_str().unwrap_or("");
            assert!(!text.is_empty(), "{}.{name} has no description", tool.name);
        }
    }
}

fn year(f: &Fixture) -> Value {
    json!(f.fiscal_year_id)
}

fn path(f: &Fixture, name: &str) -> Value {
    json!(f.dir.path().join(name))
}

fn draft_fields(extra: Value) -> Value {
    let mut v = common::simple_args("2026-04-01", "100");
    v.as_object_mut()
        .expect("object")
        .extend(extra.as_object().expect("object").clone());
    v
}

const CALL_CASES: &[CallCase] = &[
    CallCase {
        tool: "list_accounts",
        setup: Setup::Seeded,
        args: |_| json!({}),
    },
    CallCase {
        tool: "get_account_balance",
        setup: Setup::Seeded,
        args: |_| json!({"account": 1930}),
    },
    CallCase {
        tool: "create_account",
        setup: Setup::Seeded,
        args: |_| json!({"number": 1931, "name": "Bank 2"}),
    },
    CallCase {
        tool: "deactivate_account",
        setup: Setup::Seeded,
        args: |_| json!({"number": 1930}),
    },
    CallCase {
        tool: "get_settings",
        setup: Setup::Seeded,
        args: |_| json!({}),
    },
    CallCase {
        tool: "update_settings",
        setup: Setup::Seeded,
        args: |_| json!({"name": "Renamed AB"}),
    },
    CallCase {
        tool: "lock_period",
        setup: Setup::Seeded,
        args: |_| json!({"through": "2026-01-31"}),
    },
    CallCase {
        tool: "list_fiscal_years",
        setup: Setup::Seeded,
        args: |_| json!({}),
    },
    CallCase {
        tool: "create_fiscal_year",
        setup: Setup::Seeded,
        args: |_| json!({"start": "2027-01-01", "end": "2027-12-31"}),
    },
    CallCase {
        tool: "close_fiscal_year",
        setup: Setup::Seeded,
        args: |f| json!({"fiscal_year_id": year(f), "confirm_irreversible": true}),
    },
    CallCase {
        tool: "create_draft",
        setup: Setup::Seeded,
        args: |_| common::simple_args("2026-04-01", "100"),
    },
    CallCase {
        tool: "update_draft",
        setup: Setup::WithDraft,
        args: |f| draft_fields(json!({"draft_id": f.draft_id})),
    },
    CallCase {
        tool: "delete_draft",
        setup: Setup::WithDraft,
        args: |f| json!({"draft_id": f.draft_id}),
    },
    CallCase {
        tool: "list_drafts",
        setup: Setup::WithDraft,
        args: |_| json!({}),
    },
    CallCase {
        tool: "post_draft",
        setup: Setup::WithDraft,
        args: |f| json!({"draft_id": f.draft_id}),
    },
    CallCase {
        tool: "record_voucher",
        setup: Setup::Seeded,
        args: |_| common::simple_args("2026-04-01", "100"),
    },
    CallCase {
        tool: "storno_voucher",
        setup: Setup::WithPosted,
        args: |f| json!({"voucher_id": f.voucher_id, "date": "2026-03-20"}),
    },
    CallCase {
        tool: "list_vouchers",
        setup: Setup::WithPosted,
        args: |_| json!({}),
    },
    CallCase {
        tool: "get_voucher",
        setup: Setup::WithPosted,
        args: |f| json!({"voucher_id": f.voucher_id}),
    },
    CallCase {
        tool: "saldobalans",
        setup: Setup::WithPosted,
        args: |f| json!({"fiscal_year_id": year(f)}),
    },
    CallCase {
        tool: "resultatrakning",
        setup: Setup::WithPosted,
        args: |f| json!({"fiscal_year_id": year(f)}),
    },
    CallCase {
        tool: "balansrakning",
        setup: Setup::WithPosted,
        args: |_| json!({"as_of": "2026-06-30"}),
    },
    CallCase {
        tool: "huvudbok",
        setup: Setup::WithPosted,
        args: |_| json!({"account": 1930, "from": "2026-01-01", "to": "2026-12-31"}),
    },
    CallCase {
        tool: "grundbok",
        setup: Setup::WithPosted,
        args: |_| json!({"from": "2026-01-01", "to": "2026-12-31"}),
    },
    CallCase {
        tool: "verifikationslista",
        setup: Setup::WithPosted,
        args: |f| json!({"fiscal_year_id": year(f)}),
    },
    CallCase {
        tool: "list_audit_events",
        setup: Setup::WithPosted,
        args: |_| json!({"limit": 10}),
    },
    CallCase {
        tool: "moms_report",
        setup: Setup::WithPosted,
        args: |_| json!({"period": "2026-Q1"}),
    },
    CallCase {
        tool: "create_moms_settlement_draft",
        setup: Setup::WithPosted,
        args: |_| json!({"period": "2026-Q1"}),
    },
    CallCase {
        tool: "export_sie4",
        setup: Setup::WithPosted,
        args: |f| json!({"fiscal_year_id": year(f), "output_path": path(f, "out.se")}),
    },
    CallCase {
        tool: "import_sie4",
        setup: Setup::WithSieFile,
        args: |f| json!({"input_path": f.sie_file}),
    },
    CallCase {
        tool: "export_ink2_sru",
        setup: Setup::ClosedYear,
        args: |f| {
            json!({
        "fiscal_year_id": year(f), "output_dir": path(f, "sru"), "postnr": "11122",
        "postort": "Stockholm", "uppdragstagare_bitratt": false, "reviderad": false})
        },
    },
    CallCase {
        tool: "render_k2",
        setup: Setup::ClosedYear,
        args: |f| {
            json!({
        "fiscal_year_id": year(f), "output_path": path(f, "ar.md"),
        "allmant_om_verksamheten": "Konsultverksamhet", "vasentliga_handelser": "Inga",
        "medelantal_anstallda": 1, "styrelse": ["Anna Andersson"]})
        },
    },
    CallCase {
        tool: "vat_report",
        setup: Setup::WithPosted,
        args: |_| json!({"start": "2026-01-01", "end": "2026-03-31"}),
    },
];

#[tokio::test]
async fn test_every_registered_tool_has_a_call_case() {
    let registered: BTreeSet<String> = registered_tools()
        .await
        .into_iter()
        .map(|t| t.name.to_string())
        .collect();
    let cased: BTreeSet<String> = CALL_CASES.iter().map(|c| c.tool.to_string()).collect();
    assert_eq!(cased, registered);
    for case in CALL_CASES {
        let f = fixture(case.setup).await;
        let args = (case.args)(&f);
        let result = call(&f.h, case.tool, args).await;
        assert!(result.is_ok(), "{}: {:?}", case.tool, result.err());
    }
}
