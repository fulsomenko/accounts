# accounting

Double-entry bookkeeping for a Swedish aktiebolag: BAS 2026 chart of accounts, verifikationer in numbered series per räkenskapsår, SIE 4 export and import, momsdeklaration, bokslut, INK2 as SRU files and a K2 årsredovisning. Written in Rust, with a CLI, a TUI, an MCP server and an HTTP server over one storage port.

## Status and scope

Version 0.1.0. Out of scope in v1:

- Multi-currency
- Payroll and AGI
- Invoices and kund-/leverantörsreskontra
- Bank import and reconciliation
- File storage for underlag (vouchers hold references only)
- Authentication
- iXBRL submission to Bolagsverket (the K2 document is rendered for manual filing through Bolagsverket's e-tjänst)
- SIE5
- Tax computation (the figure is supplied by the caller)
- Periodiseringsfond

## Install

With Nix, each binary is its own package:

```bash
nix build .#cli      # accounting
nix build .#tui      # accounting-tui
nix build .#mcp      # accounting-mcp
nix build .#server   # accounting-server
```

Or with cargo:

```bash
cargo build --release
```

## Data locators

Every program takes a locator saying where the books are:

| Locator | Backend |
|---|---|
| a path ending `.sqlite`, `.sqlite3` or `.db` | SQLite file |
| `memory:` | in-memory, discarded on exit |
| `http://host:port` or `https://host:port` | a running `accounting-server` |

One SQLite file holds the books of one company. The CLI reads the locator from `--data` or `ACCOUNTING_DATA` (default `accounting.sqlite`). `sie import` works only against a local `.sqlite` or `memory:` locator, because the HTTP backend does not support importing numbered vouchers.

## Quick start

```bash
export ACCOUNTING_DATA=books.sqlite

accounting init --company "Exempel AB" --org-number 556677-8899 \
  --year-start 2025-01-01 --year-end 2025-12-31

# opening balance in the IB series
accounting voucher create --series IB --date 2025-01-01 \
  --description "Ingående balans" --line 1930:d:50000 --line 2081:c:50000

# a sale with 25% moms: ACCOUNT:SIDE:AMOUNT[:VATCODE]
accounting voucher create --date 2025-02-10 --description "Konsultarvode" \
  --line 1930:d:12500 --line 3001:c:10000:out25 --line 2611:c:2500 \
  --underlag file:///home/me/underlag/faktura-1.pdf

accounting voucher list                       # prints each voucher id
accounting voucher storno <voucher-id> --date 2025-02-11
accounting report saldobalans --year 2025
accounting moms report --period 2025-Q1
accounting sie export --year 2025 -o 2025.se
accounting bokslut close --year 2025 --tax 0
accounting ink2 export --year 2025 -o ink2 --postnr 11122 --postort Stockholm
accounting k2 render --year 2025 --verksamhet verksamhet.txt \
  --handelser handelser.txt --styrelse "Anna Andersson" -o arsredovisning.md
accounting audit list --from 2025-01-01 --to 2025-12-31
```

`voucher create --draft` saves a draft instead of posting it. Posted vouchers are immutable: a correction is a storno voucher followed by a new voucher. `bokslut close` is final, and a closed year cannot be reopened.

## Scripting

`--json` prints a one-line envelope on stdout. Amounts are strings, never floats.

```json
{"success":true,"api_version":"v1","data":{"account":{"number":1930,"name":"Företagskonto","class":"asset","sru_code":null,"vat_box":null,"active":true},"balance":"0.00"}}
```

On failure the envelope is `{"success":false,"api_version":"v1","error":{"code":"NOT_FOUND","message":"..."}}` on stderr.

| Exit code | Meaning |
|---|---|
| 0 | success (also `--help`, `--version`) |
| 1 | the books refused it: validation, not found, period locked |
| 2 | usage error: unknown subcommand, malformed date, line or voucher id; the store is never opened |
| 3 | storage or IO failure: unopenable database, unreadable or unwritable file |

## TUI

```bash
accounting-tui --data books.sqlite --actor me
```

Tabs are Konton, Verifikationer, Rapporter and Räkenskapsår; `?` lists the keys of the active view. The full keybinding table is in the `accounting-tui` section of [CLAUDE.md](CLAUDE.md).

## MCP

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

The server speaks MCP over stdio and takes the locator as its argument (or `ACCOUNTING_DATA`). The tool table is in the `accounting-mcp` section of [CLAUDE.md](CLAUDE.md).

## HTTP server and remote use

```bash
accounting-server books.sqlite --addr 127.0.0.1:5178
accounting --data http://127.0.0.1:5178 report saldobalans --year 2025
accounting-tui --data http://127.0.0.1:5178
```

The server takes a required locator (or `ACCOUNTING_LOCATOR`) and binds to `127.0.0.1:5178` unless `--addr` or `ACCOUNTING_ADDR` says otherwise. There is no authentication in v1, so bind to localhost only. The server allocates voucher numbers.

## Architecture

Every crate depends only on crates above it in this list:

```
accounting-core            errors and result alias
accounting-domain          pure logic: money, accounts, vouchers, reports, moms, bokslut, SIE, SRU, K2
accounting-api             wire DTOs and error codes
accounting-backend         the storage port and the backend registry
accounting-backend-memory  in-memory adapter and the shared contract test suite
accounting-backend-sqlite  SQLite adapter
accounting-backend-http    HTTP client adapter
accounting-service         AccountingContext and the operations every app uses
accounting-server          axum HTTP server
accounting-cli / accounting-tui / accounting-mcp
```

The domain has no async, no I/O and no wall clock. Atomic operations such as posting a voucher (number allocation, insert, storno marking, audit event) are single port methods that every adapter implements in one transaction.

## Compliance documents

- [docs/systemdokumentation.md](docs/systemdokumentation.md) describes the system according to BFNAR 2013:2 kapitel 9.
- [docs/behandlingshistorik.md](docs/behandlingshistorik.md) describes the audit trail and logs every change to the bookkeeping system.

Räkenskapsinformation is retained until the end of the seventh calendar year after the year in which the räkenskapsår ended (BFL 7 kap 2 §). What is archived and where is in section 5 of the systemdokumentation.

## Development

```bash
nix develop
cargo test --workspace --all-features
cargo clippy --all-targets --all-features -- -D warnings
cargo fmt --all -- --check
```

Commit messages follow `<type>(<scope>): <description>`; see [CLAUDE.md](CLAUDE.md).

## License

Apache-2.0
