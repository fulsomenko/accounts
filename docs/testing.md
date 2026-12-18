# Testing reference

## Where tests live

| Crate | Test type | Location |
|---|---|---|
| `accounting-core` | Inline `#[cfg(test)]` | `src/error.rs` |
| `accounting-domain` | Inline `#[cfg(test)]` | Each module's `tests.rs`/`*_tests.rs` or `tests/` directory under `src/` (fixtures in `tests/fixtures`) |
| `accounting-api` | Inline `#[cfg(test)]` | DTO and error-mapping tests in `src/` |
| `accounting-backend` | Integration `tests/` | `tests/{posting,posting_import,factory,filters,error_mapping}.rs` |
| `accounting-backend-memory` | Contract suite | `tests/contract.rs` runs `backend_contract_tests!`; the macro lives behind feature `test-helpers` |
| `accounting-backend-sqlite` | Contract suite | `tests/contract.rs` against a tempfile database, plus inline migration and schema tests |
| `accounting-backend-http` | Contract suite | `tests/contract.rs` against an in-process `accounting-server`, plus `tests/{errors,locator_routing,probe,runtime}.rs` |
| `accounting-service` | Integration `tests/` | `tests/context_*_tests.rs` (operations over `AccountingContext`), `tests/{close_year,moms,sie4_import,sie4_export,ink2_export,k2_render}_tests.rs`, `tests/registry_tests.rs` |
| `accounting-cli` | Integration `tests/` | `tests/cli_*_tests.rs` and per-command files (uses `assert_cmd`; golden files in `tests/golden`) |
| `accounting-tui` | Unit + integration | pure view-model and reducer tests under `src/views/` and `src/keymap.rs`; `tests/tui_tests.rs` |
| `accounting-mcp` | Integration `tests/` | `tests/mcp_tests.rs`, `tests/mcp_files_tests.rs`, `tests/tool_list_pin.rs` (every tool called through a duplex rmcp client) |
| `accounting-server` | Integration `tests/` | `tests/{health,vouchers,errors,entities,reports}.rs` (in-process router, feature `test-helpers`) |

## Contract suite

`accounting-backend-memory` (feature `test-helpers`) defines what a correct
backend is; every adapter invokes `backend_contract_tests!`.
`cargo test --workspace --all-features` runs it.

## Test naming

```rust
#[test]
fn test_create_journal_entry_imbalanced_returns_error() { ... }

#[tokio::test]
async fn test_post_journal_entry_moves_to_posted() { ... }
```

## Coverage

`cargo tarpaulin --workspace --all-features` (warn-only in CI). Target:
100% line coverage — an uncovered line is dead code (delete it) or untested
behaviour (add a test).
