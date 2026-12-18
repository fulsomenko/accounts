# CLAUDE.md — Swedish Accounting System

This file provides guidance to Claude Code when working with code in this repository.

---

## Project Overview

A **double-entry Swedish accounting system** written in Rust, comprising:

- **TUI** — Ratatui-based terminal user interface for interactive account/ledger browsing
- **CLI** — Clap-based command-line interface for scripting and batch operations
- **MCP server** — Model Context Protocol server for AI assistant integration
- **HTTP server**: axum server exposing the storage port and reports, with a matching HTTP backend client
- **Domain library**: Pure business logic: vouchers, reports, moms, bokslut, BAS chart of accounts, SIE, SRU, K2
- **Backends**: One storage port with in-memory, SQLite and HTTP adapters
- **Service library**: `AccountingContext` and the operations every app consumes

All accounting data conforms to the **Swedish BAS 2026** chart of accounts and the **SIE 4** format.

---

## Architecture Philosophy (SOLID + Dependency Graph)

Every layer may only depend on layers below it:

```
accounting-core            <- error types, type aliases (AccountingError, AccountingResult)
       |
accounting-domain          <- pure domain logic (no async, no I/O, no Utc::now()/Uuid::new_v4())
       |
accounting-api             <- wire DTOs, ApiError/ErrorCode (serde only)
       |
accounting-backend         <- storage port: AccountingBackend traits, StorageError, BackendRegistry
       |
accounting-backend-memory  <- in-memory adapter + shared contract suite (feature test-helpers)
accounting-backend-sqlite  <- SQLite adapter
accounting-backend-http    <- reqwest client adapter for accounting-server
       |
accounting-service         <- AccountingContext + AccountingOperations
       |
accounting-server          <- axum HTTP server binary
accounting-cli             <- Clap CLI binary
accounting-tui             <- Ratatui TUI binary
accounting-mcp             <- rmcp MCP server binary
```

Rule: `accounting-domain` has no async, no I/O, and never calls `Utc::now()` or `Uuid::new_v4()`; time and ids come in through the `Clock` and `IdGen` traits.

No upward dependencies. No circular imports.

---

## Workspace Structure

| Crate | Purpose |
|---|---|
| `accounting-core` | `AccountingError` enum, `AccountingResult<T>` alias, re-exports `Decimal`, `Uuid`, `NaiveDate` |
| `accounting-api` | Wire-format DTOs, `ApiError`/`ErrorCode` and the `AccountingError` mapping shared by the HTTP server and client; `Amount` travels as a two-decimal string |
| `accounting-domain` | Pure domain: `Amount`, `Account`, `FiscalYear`, `DraftVoucher`/`PostedVoucher`, `AuditEvent`, report projections, momsdeklaration, closing vouchers, SIE 4, SRU, K2 |
| `accounting-backend` | `AccountingBackend` port traits, `StorageError`, `BackendRegistry`, `prepare_post` posting helper |
| `accounting-backend-memory` | In-memory `AccountingBackend` (`MemoryBackend`, `MemoryBackendFactory`) and, behind feature `test-helpers`, the shared backend contract suite (`backend_contract_tests!`) |
| `accounting-backend-sqlite` | SQLite `AccountingBackend` (`SqliteBackend`, `SqliteBackendFactory`): relational schema, ordered migrations recorded in `schema_migrations`, atomic posting in `BEGIN IMMEDIATE` transactions, immutability enforced by triggers |
| `accounting-backend-http` | HTTP `AccountingBackend` (`HttpBackend`, `HttpBackendFactory`): forwards every port call to `accounting-server` with reqwest on the caller's runtime; claims `http(s)://` locators and records a compatibility notice at probe |
| `accounting-service` | `AccountingContext` implementing `AccountingOperations` over `Arc<dyn AccountingBackend>`, `open_context()`, `default_registry()` |
| `accounting-cli` | `accounting` binary: init/account/voucher/fiscal-year/bokslut/report/moms/sie/settings/audit/ink2/k2 subcommands |
| `accounting-tui` | `accounting-tui` binary — live Ratatui dashboard |
| `accounting-mcp` | `accounting-mcp` binary — MCP server with tool handlers |
| `accounting-server` | `accounting-server` binary — axum HTTP server serving the port routes and report routes with the `accounting-api` DTOs |

---

## Development Environment

The project uses **Nix** for a reproducible development environment:

```bash
nix develop          # enter dev shell (provides rustup, cargo-watch, bacon, cargo-tarpaulin, ...)
nix build .#cli      # also .#tui, .#mcp, .#server; .#default is the CLI
```

kanban crates come from `https://github.com/kanban-rs/kanban` pinned by `rev` in the root `Cargo.toml`; bump the rev in all four lines at once and commit the regenerated `Cargo.lock`.

---

## Common Commands

```bash
# Build
cargo build --workspace

# Test (all crates)
cargo test --workspace

# Coverage (requires cargo-tarpaulin from nix shell)
cargo tarpaulin --workspace --out Html

# Watch / incremental
cargo watch -x "test --workspace"
bacon

# Lint
cargo clippy --all-targets --all-features -- -D warnings
cargo fmt --all -- --check

# CLI smoke test
cargo run -p accounting-cli -- --data /tmp/test.sqlite init --company "Test AB" --org-number 556677-8899 --year-start 2024-01-01 --year-end 2024-12-31
cargo run -p accounting-cli -- --data /tmp/test.sqlite account list
cargo run -p accounting-cli -- --data /tmp/test.sqlite report saldobalans --year 2024
```

---

## Crate Descriptions

### `accounting-core`
Foundational types shared by every crate. Keep this crate minimal — no domain logic here.

Key exports: `AccountingError`, `AccountingResult<T>`, `Decimal`, `Uuid`, `NaiveDate`, `DateTime<Utc>`.

### `accounting-domain`
Pure, side-effect-free business logic.

- **Models**: `Amount` (two decimals, half away from zero), `AccountNumber`, `Account`, `FiscalYear`, `CompanySettings`, `DraftVoucher`, `PostedVoucher`, `VoucherNumber`, `AuditEvent`, `VatCode`, `MomsRuta`
- **Projections**: `reports` (balances, saldobalans, huvudbok, grundbok, verifikationslista, resultaträkning, balansräkning) and `moms` (momsdeklaration and the settlement voucher)
- **Generators**: `closing` (bokslut vouchers), `generators` (accrual pairs, depreciation schedules), `PostedVoucher::storno`
- **Filing formats**: `sie4` (writer and parser), `sru` (INK2 files)
- **K2**: `k2::build_k2` builds the årsredovisning of a closed year (BAS range mapping, previous-year column, flerårsöversikt) and `k2::render_markdown` renders it
- **Chart**: the BAS 2026 seed is `data/bas2026.csv`, provenance in `data/bas2026.source.txt`

### `accounting-api`
Wire-format DTOs under `v1`, `ApiError`/`ErrorCode` and the `AccountingError` mapping. Depends only on core and domain.

### `accounting-backend`
The storage port: `AccountingBackend` composed of `AccountStore`, `FiscalYearStore`, `VoucherStore`, `SettingsStore` and `AuditLog`, typed `StorageError`, `BackendFactory` and `BackendRegistry` (locator routing), and the shared posting helpers `resolve_year` and `prepare_post`.

### `accounting-backend-memory`
In-memory adapter (`MemoryBackend`) and, behind feature `test-helpers`, the contract suite macro `backend_contract_tests!` that every adapter invokes.

### `accounting-backend-sqlite`
Relational SQLite storage for the `AccountingBackend` port.

- Schema in `src/schema.sql` (migration 1), applied once and recorded in `schema_migrations`; a database newer than the binary is refused
- Every write runs in `BEGIN IMMEDIATE` on a 4-connection WAL pool with `synchronous = FULL`
- Triggers reject edits and deletes of posted vouchers, voucher lines and audit events
- Runs the shared contract suite from `accounting-backend-memory` against a tempfile database

### `accounting-backend-http`
HTTP storage for the `AccountingBackend` port, enabled through the `http` feature of `accounting-service` (on by default in the cli, tui and mcp).

- Open a remote ledger: `accounting-tui --data http://127.0.0.1:5178`
- `import_posted` is declined with `StorageUnsupported` because the server has no import route
- Runs the shared contract suite against a live in-process `accounting-server`

### `accounting-service`
High-level operations over the storage port.

- `AccountingContext` implements `AccountingOperations` over an `Arc<dyn AccountingBackend>` with injected clock and ids; mutations return an `Invalidation`; `open_context(locator, &default_registry())` opens a backend without writing

### `accounting-cli`
Entry point: `src/main.rs` → `CliApp::run()`.

Subcommands: `init`, `account {list,show,create,deactivate}`, `voucher {list,show,post,create,storno,draft {update,delete},generate {accrual,depreciation}}`, `report {saldobalans,balansrakning,resultatrakning,huvudbok,grundbok,verifikationslista}`, `vat report`, `moms {report,settle}`, `fiscal-year {create,list,lock}`, `bokslut close --year YYYY [--tax AMOUNT]`, `sie {export,import}`, `settings {show,set}`, `audit list [--from D] [--to D] [--limit N]`, `ink2 export --year YYYY -o DIR --postnr NNNNN --postort ORT [--adress A] [--uppdragstagare ja|nej] [--revision ja|nej] [--adjust FIELD=AMOUNT]`, `k2 render --year YYYY --verksamhet FILE --handelser FILE --styrelse NAME [--styrelse NAME] [-o FILE] [--anstallda N] [--anstallda-foregaende N] [--utdelning AMOUNT]`. The legacy names `journal`, `trial-balance`, `balance-sheet` and `income-statement` remain hidden aliases.

Global flags: `--data <locator>` (a `.sqlite`/`.db` path or `memory:`, env `ACCOUNTING_DATA`, default `accounting.sqlite`), `--by <name>` (recorded as `posted_by` and audit actor, env `ACCOUNTING_ACTOR`, default `cli`), `--json` (print the result as a one-line envelope on stdout).

```json
{"success":true,"api_version":"v1","data":{"account":{"number":1930,"name":"Företagskonto","class":"asset","sru_code":null,"vat_box":null,"active":true},"balance":"0.00"}}
```

On failure the envelope is `{"success":false,"api_version":"v1","error":{"code":"NOT_FOUND","message":"..."}}` on stderr; without `--json` stderr is `Error: <message>`. Amounts are strings, never floats.

| Exit code | Meaning |
|---|---|
| 0 | success (also `--help`, `--version`) |
| 1 | the books refused it: validation, not found, period locked (ApiError 4xx) |
| 2 | usage error: unknown subcommand, malformed date, line or voucher id (clap); the store is never opened |
| 3 | storage or IO failure: unopenable database, unreadable or unwritable file (ApiError 5xx) |

`sie import FILE` stores numbered vouchers under their original series and number through `VoucherStore::import_posted` (atomic, gap-free per series and year), keeping regdatum and sign. SIE cannot carry three fields, so an imported voucher has no `storno_of`/`stornoed_by` link, no `underlag`, and no per-line `vat_code`.

`ink2 export` writes `INFO.SRU` and `BLANKETTER.SRU` (ISO-8859-1, CRLF) for a closed year: INK2 page 1 draft, INK2R and INK2S aggregated from the balances through the account ranges in `accounting-domain/data/bas2026_ink2.csv` and the SKV field tables `ink2r_fields.csv`/`ink2s_fields.csv`. Tax adjustments are caller-supplied with `--adjust`; tax is not computed.

### `accounting-tui`
Ratatui app over `Arc<AccountingContext>`; state refreshes from the `Invalidation` every mutation returns, and errors show in a footer status line.

Flags: `--data <locator>` (a `.sqlite`/`.db` path or `memory:`, env `ACCOUNTING_DATA`), `--actor <name>` (recorded as `posted_by`, env `ACCOUNTING_ACTOR`, default `tui`).

Tabs: `1` Konton, `2` Verifikationer, `3` Rapporter, `4` Räkenskapsår; `q` quits; `?` opens a help popup listing the keys of the active view (typed as text while editing a form field). Keybindings live in `src/keymap.rs`; the footer is generated from it and `test_every_hint_is_handled_by_its_reducer` pins each hint to its reducer.

Voucher form: `j`/`k`/`Tab` move between fields (date, description, underlag, then account, D/C, amount and VAT code per line), `i`/`Enter`/`Space` edit a field, `Space` toggles D/C or cycles the VAT code, `+`/`-` add or remove a line (Normal mode only; Insert mode types them), `Ctrl-S` saves the draft, `Esc` leaves Insert mode and then the form. `,` is stored as the decimal point. Voucher list: `n` new, `Enter` edit draft, `P` post draft, `D` delete draft, `S` storno a posted voucher.

| View | Keys |
|---|---|
| Konton | `j/k` scroll, `Enter` huvudbok for the selected account |
| Huvudbok | `j/k` scroll, `[`/`]` previous/next fiscal year, `d` custom range (`YYYY-MM-DD..YYYY-MM-DD`), `Esc` back |
| Rapporter | `Tab`/`BackTab` next/previous report (Saldobalans, Resultaträkning, Balansräkning, Moms), `j/k` scroll, `[`/`]` previous/next fiscal year, as-of year or VAT period, `Esc` back |
| Balansräkning | as Rapporter, plus `d` custom as-of date (`YYYY-MM-DD`) |
| Räkenskapsår | `j/k` scroll; read-only list with status and `locked_through` |
| Verifikationer | `j/k` scroll, `n` starts a voucher form, `Enter`/`e` resumes a draft, `P` posts the selected draft, `Ctrl-S` in the form saves a draft (it never posts) |

Display logic lives in pure view models under `src/views/` (a `ReportTable` of strings), tested without a terminal.

### `accounting-mcp`
MCP server using `rmcp` 0.11 with stdio transport.

<!-- mcp-tools:start -->
| Tool | Purpose |
|---|---|
| `balansrakning` | Balance sheet as of a date |
| `close_fiscal_year` | Close a fiscal year (irreversible, needs confirmation) |
| `create_account` | Add an account to the chart |
| `create_draft` | Create a draft voucher |
| `create_fiscal_year` | Create a fiscal year |
| `create_moms_settlement_draft` | Draft the VAT settlement voucher for a period |
| `deactivate_account` | Deactivate an account |
| `delete_draft` | Delete a draft voucher |
| `export_ink2_sru` | Write INFO.SRU and BLANKETTER.SRU for a closed year |
| `export_sie4` | Write a SIE 4 file for a fiscal year |
| `get_account_balance` | One account with its balance |
| `get_settings` | Company settings and period lock |
| `get_voucher` | One posted voucher with storno links |
| `grundbok` | Posted vouchers in a date range, in voucher order |
| `huvudbok` | General ledger for one account with running balance |
| `import_sie4` | Import a SIE 4 file |
| `list_accounts` | Chart of accounts with balances |
| `list_audit_events` | Audit events in append order |
| `list_drafts` | All draft vouchers |
| `list_fiscal_years` | Fiscal years with ids and status |
| `list_vouchers` | Posted vouchers, filterable |
| `lock_period` | Lock the books through a date |
| `moms_report` | Momsdeklaration boxes for a VAT period |
| `post_draft` | Post a draft voucher |
| `record_voucher` | Create and post a voucher in one step |
| `render_k2` | Render the K2 annual report as Markdown |
| `resultatrakning` | Income statement for a fiscal year |
| `saldobalans` | Trial balance for a fiscal year |
| `storno_voucher` | Reverse a posted voucher (the only correction path) |
| `update_draft` | Replace the content of a draft voucher |
| `update_settings` | Change company settings |
| `vat_report` | VAT boxes for a date range (legacy) |
| `verifikationslista` | Posted vouchers of a year in number order |
<!-- mcp-tools:end -->

`list_accounts` and `get_account_balance` return balances in the presented sign (equity, liabilities and revenue positive); `saldobalans` keeps the internal debit minus credit sign.

### `accounting-server`
Axum 0.8 server that opens an `AccountingContext` from a locator and serves one route per storage port method (`/v1/accounts`, `/v1/vouchers`, ...), the report routes under `/v1/reports/*` and `GET /health`.

Run the server: `cargo run -p accounting-server -- memory:` (binds `127.0.0.1:5178`; `--addr` or `ACCOUNTING_ADDR` overrides, IP literals only). Remote locators are refused. Every error response is the `ApiError` envelope.

---

## Compliance documents

- `docs/systemdokumentation.md` is the systemdokumentation required by BFL 5 kap 11 § (BFNAR 2013:2 kapitel 9)
- `docs/behandlingshistorik.md` is the behandlingshistorik: the audit event kinds and the dated log of changes to the system

A PR that changes a behandlingsregel (anything listed in systemdokumentation section 8) or the kontoplan mapping appends a row to the Förändringar table in docs/behandlingshistorik.md in the same PR. Both documents are written in Swedish.

---

## Code Style Guidelines

- Prefer `&str` parameters over `String` for read-only string arguments
- Keep functions <= 30 lines; split larger ones
- Use `thiserror` for error types in every library crate (core, domain, api, backend and its adapters, service)
- Use `anyhow` **only** in binary entry points (`main.rs` of cli/tui/mcp)
- Newtype pattern for domain identifiers (e.g., `VoucherNumber(String)`)
- No `unwrap()` or `expect()` in library code; propagate errors with `?`
- No file longer than 300 lines
- No inline comments unless explaining non-obvious business logic; public API items get doc comments

---

## Testing

### TDD Workflow

**Red → Green → Refactor**

1. Write a failing test that names the behaviour: `test_<scenario>_<expected>`
2. Write the minimum code to make it pass
3. Refactor for clarity without breaking the test

### Test Naming

```rust
#[test]
fn test_create_journal_entry_imbalanced_returns_error() { ... }

#[tokio::test]
async fn test_post_journal_entry_moves_to_posted() { ... }
```

### Contract suite

`accounting-backend-memory` (feature `test-helpers`) defines what a correct backend is; every adapter invokes `backend_contract_tests!`. `cargo test --workspace --all-features` runs it.

### Coverage Matrix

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

---

## Development Workflow

1. **Tests First** — write tests before implementation
2. **Domain First**: implement pure domain logic in `accounting-domain` before touching storage
3. **Backend contract**: add the behaviour to the port in `accounting-backend` and a case to the contract suite in `accounting-backend-memory`
4. **Adapters**: implement it in the memory, SQLite and HTTP backends until the contract suite passes
5. **Service**: add the `AccountingOperations` method; test with `AccountingContext` over a memory or tempfile backend
6. **Apps**: wire the CLI, TUI, MCP and server; smoke-test with `assert_cmd`

---

## Commit Convention

```
<type>(<scope>): <description>

Types: feat | fix | refactor | test | docs | chore | perf
Scope: core | domain | api | backend | backend-memory | backend-sqlite | backend-http | service | server | cli | tui | mcp | nix | ci | workspace
```

Drop the `accounting-` prefix from scope names.

---

## Git Flow

- GitHub (`origin`, `fulsomenko/accounts`) is primary; GitLab (`gitlab` remote) is a mirror pushed after every GitHub push.
- Feature branches are **squash-merged into `develop`** (the staging ground).
- `develop` is **merged into `master`** (merge commit) to cut a release.
- Both branches are protected: a pull request is required and CI must pass, including for the repository owner.
- Release commits (version bump + aggregated changelog, generated from the changesets in `.changeset/`) land on `develop` via a PR *before* the develop→master merge; the post-merge workflow on `master` tags the release and builds the binaries.

Examples:
```
feat(domain): add period lock blocks_date helper
fix(backend-sqlite): reject a duplicate account number with a conflict
test(service): add close year integration tests
chore(nix): add cargo-tarpaulin and bacon to dev shell
```

---

## Changeset & Release

Releases are managed with changesets. To record a change:

```bash
./scripts/create-changeset.sh
```

To bump versions:

```bash
./scripts/bump-version.sh
```

Crates are not published to crates.io (they depend on kanban by git rev); releases are the nix packages.
