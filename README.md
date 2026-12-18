# accounts

**Swedish double-entry bookkeeping that runs in your terminal — and your AI assistant can run it for you.**

`accounts` is a complete bokföringsystem for the Swedish company: BAS 2026 chart of accounts, immutable numbered vouchers, momsdeklaration, bokslut, SIE 4 export and import, INK2 as SRU files, and a K2 årsredovisning. One SQLite file holds the books of one company. No cloud, no subscription, no vendor in the middle.

## Why

- **Self-hosted.** Your books, your disk, your backups. One SQLite file — or `memory:` for experiments.
- **Compliance built in, not bolted on.** Posted vouchers are immutable: a correction is a storno, never an edit. Period locks, an append-only audit trail, and a systemdokumentation per BFNAR 2013:2 kap 9 ship with the code.
- **AI-native.** An MCP server exposes the whole operation surface. Let your assistant draft vouchers, run reports, and prepare an INK2 file — you review and approve.
- **Scriptable.** Every command speaks a one-line JSON envelope with a documented exit-code contract.
- **Honest about scope.** Apache-2.0, and the out-of-scope list is part of this README, not a footnote.

## The four binaries

| Binary | What it is |
|---|---|
| `accounting` | CLI — everything, scriptable |
| `accounting-tui` | Terminal dashboard (Ratatui): accounts, vouchers, reports, fiscal years |
| `accounting-mcp` | MCP server over stdio — the AI integration point |
| `accounting-server` | HTTP server — one route per storage operation, for remote use |

## Quick start

With Nix, each binary is its own package:

```bash
nix build .#cli      # also .#tui, .#mcp, .#server
```

Or with cargo: `cargo build --release`. Then:

```bash
export ACCOUNTING_DATA=books.sqlite

accounting init --company "Exempel AB" --org-number 556677-8899 \
  --year-start 2025-01-01 --year-end 2025-12-31

# a sale with 25% moms — lines are ACCOUNT:SIDE:AMOUNT[:VATCODE]
accounting voucher create --date 2025-02-10 --description "Konsultarvode" \
  --line 1930:d:12500 --line 3001:c:10000:out25 --line 2611:c:2500

accounting report saldobalans --year 2025
accounting moms report --period 2025-Q1
accounting sie export --year 2025 -o 2025.se
```

`voucher create --draft` saves a draft instead of posting. `bokslut close --year YYYY` is final; a closed year cannot be reopened.

## Let your AI assistant do the bokföring

```json
{
  "mcpServers": {
    "accounting": {
      "command": "accounting-mcp",
      "args": ["/path/to/books.sqlite"]
    }
  }
}
```

Then ask it to book a voucher, pull a saldobalans, or draft the momsdeklaration for a period. The server speaks MCP over stdio and takes the locator as its argument (or `ACCOUNTING_DATA`). The full tool list is in the `accounting-mcp` section of [CLAUDE.md](CLAUDE.md).

## Scripting

`--json` prints a one-line envelope on stdout; amounts are strings, never floats. The full contract — envelope shape and exit codes — is in [docs/scripting.md](docs/scripting.md).

## Data locators

| Locator | Backend |
|---|---|
| a path ending `.sqlite`, `.sqlite3` or `.db` | SQLite file |
| `memory:` | in-memory, discarded on exit |
| `http://host:port` or `https://host:port` | a running `accounting-server` |

Run one with `accounting-server books.sqlite --addr 127.0.0.1:5178` and point the CLI or TUI at it for remote use. There is no authentication in v1 — bind to localhost only.

## Out of scope in v1

Multi-currency; payroll and AGI; invoices and kund-/leverantörsreskontra; bank import and reconciliation; file storage for underlag (vouchers hold references only); authentication; iXBRL submission to Bolagsverket (the K2 document is rendered for manual filing through Bolagsverket's e-tjänst); SIE5; tax computation (the figure is supplied by the caller); periodiseringsfond.

## Compliance documents

- [docs/systemdokumentation.md](docs/systemdokumentation.md) — the system documentation required by BFL 5 kap 11 § (BFNAR 2013:2 kap 9).
- [docs/behandlingshistorik.md](docs/behandlingshistorik.md) — the audit event kinds and the dated log of changes to the bookkeeping system.

Räkenskapsinformation is retained until the end of the seventh calendar year after the year in which the räkenskapsår ended (BFL 7 kap 2 §).

## How this sustains itself

The ledger, the reports, the SIE/SRU/K2 exports and the MCP server are open source under Apache-2.0 and stay that way — nothing is removed from the core to make money. The project sustains itself through paid hosted instances, compliance updates (the Swedish rules move every year: BFNAR references, Skatteverket formats, momssatser), and support for businesses that would rather not run that treadmill themselves.

## Development

```bash
nix develop
cargo test --workspace --all-features
cargo clippy --all-targets --all-features -- -D warnings
cargo fmt --all -- --check
```

Commit messages follow `<type>(<scope>): <description>`. The crate graph, the TUI keybindings and the git flow are in [CLAUDE.md](CLAUDE.md).

## License

Apache-2.0
