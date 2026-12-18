# AGENTS.md

Guidance for AI agents (and humans) working in this repository.

## Project

**accounts** — double-entry bookkeeping for the Swedish company, in Rust.
BAS 2026 chart of accounts, immutable numbered vouchers, momsdeklaration,
bokslut, SIE 4, INK2/SRU, K2 årsredovisning. Four binaries over one storage
port: `accounting` (CLI), `accounting-tui`, `accounting-mcp`,
`accounting-server`.

Thesis: compliance-grade, self-hostable financial infrastructure for Swedish
small businesses — open core, paid convenience. Judge every change against
two questions: does it serve the business owner who runs the books, and does
it keep the compliance layer honest?

## Architecture

Strict layering; a crate may depend only on the crates above it:

```
accounting-core            AccountingError, AccountingResult, re-exported types
accounting-domain          pure logic: vouchers, reports, moms, closing, SIE, SRU, K2
accounting-api             wire DTOs, ApiError/ErrorCode (serde only)
accounting-backend         storage port traits, StorageError, prepare_post
accounting-backend-memory  in-memory adapter + the shared contract suite
accounting-backend-sqlite  SQLite adapter (WAL pool, BEGIN IMMEDIATE, triggers)
accounting-backend-http    reqwest adapter for accounting-server
accounting-service         AccountingContext + AccountingOperations
accounting-cli / -tui / -mcp / -server    the apps
```

### Core principles

1. **The domain is pure.** No async, no I/O, no `Utc::now()`, no
   `Uuid::new_v4()` in `accounting-domain`; time and ids arrive through the
   `Clock` and `IdGen` traits.
2. **One port, many adapters.** Storage is the `AccountingBackend` port;
   memory, SQLite and HTTP implement it. New storage behaviour lands as:
   port method → contract-suite case → every adapter, in that order.
3. **The contract suite defines correctness.** `backend_contract_tests!`
   (feature `test-helpers`) is what a correct backend is; every adapter runs it.
4. **Posting is one atomic operation.** Number allocation, insert, storno
   marking and audit events go through `prepare_post` in a single transaction.
5. **Corrections are vouchers, never edits.** Posted data is immutable
   (SQLite triggers enforce it); the only correction path is a storno.
6. **Compliance changes are documented changes.** A PR that changes a
   behandlingsregel (systemdokumentation section 8) or the kontoplan mapping
   appends a row to docs/behandlingshistorik.md in the same PR. Both
   compliance documents are written in Swedish.
7. **Domain first.** Pure domain logic before storage, storage before apps.

## Testing

TDD: red → green → refactor. Name tests `test_<scenario>_<expected>`.

- **100% line coverage is the target** (tarpaulin; warn-only in CI). An
  uncovered line is dead code (delete it) or untested behaviour (add a
  test). There is no third option.
- Tests earn their place: behaviour and contracts, never implementation
  trivia; one behaviour per test; no test that only restates the code.
- Domain logic: inline `tests.rs` per module. Ports: the contract suite.
  Apps: integration tests (assert_cmd, in-process router, duplex MCP
  client). TUI view models are pure and tested without a terminal.
  Where tests live per crate: [docs/testing.md](docs/testing.md).
- Amounts are two-decimal `Amount` (half away from zero) and travel as
  strings on the wire — never floats.

## Coding style

- `thiserror` for errors in every library crate; `anyhow` only in binary
  `main.rs`.
- No `unwrap()`/`expect()` in library code; propagate with `?`.
- Functions ≤ 30 lines, files ≤ 300 lines; split when exceeded.
- `&str` parameters for read-only strings; newtypes for identifiers.
- Doc comments on public items; no inline comments unless the business
  logic is non-obvious.
- `cargo fmt` and `clippy --all-targets --all-features -- -D warnings`
  clean before committing.

## Commands

```bash
cargo test --workspace --all-features
cargo clippy --all-targets --all-features -- -D warnings
cargo fmt --all -- --check
cargo tarpaulin --workspace --all-features   # coverage
nix develop                                   # reproducible toolchain
```

## Workflow

- Kanban: board `Accounting [ACC]`. One card = one branch; cards carry
  motivation, implementation steps and acceptance criteria.
- Git flow: branches squash into `develop`; `develop` merges into `master`
  (merge commit) to release. Both branches protected; PRs required.
- Commits: `<type>(<scope>): <description>` — types feat|fix|refactor|test|
  docs|chore|perf; scopes core|domain|api|backend|backend-memory|
  backend-sqlite|backend-http|service|server|cli|tui|mcp|nix|ci|workspace.
- Changesets: user-visible changes get `.changeset/*.md`
  (`./scripts/create-changeset.sh`); releases consume them.
- Reference: [docs/cli.md](docs/cli.md) (subcommands),
  [docs/tui.md](docs/tui.md) (keybindings),
  [docs/mcp-tools.md](docs/mcp-tools.md) (tool table),
  [docs/scripting.md](docs/scripting.md) (JSON envelope, exit codes),
  [docs/testing.md](docs/testing.md) (coverage matrix),
  docs/systemdokumentation.md and docs/behandlingshistorik.md (compliance,
  Swedish).
