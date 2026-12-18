# CLAUDE.md

Guidance for Claude Code working in this repository.

> `AGENTS.md` is the canonical statement of project scope, architecture,
> testing and coding standards. Keep the two in sync; when they disagree,
> AGENTS.md wins and this file gets fixed.

## Project

**accounts** — double-entry bookkeeping for the Swedish company in Rust:
BAS 2026, immutable vouchers, momsdeklaration, bokslut, SIE 4, INK2/SRU,
K2 årsredovisning. CLI, TUI, MCP server and HTTP server over one storage
port. Apache-2.0.

## Quick commands

```bash
cargo test --workspace --all-features
cargo clippy --all-targets --all-features -- -D warnings
cargo fmt --all -- --check
```

Everything else — architecture rules, testing, style, workflow — is in
[AGENTS.md](AGENTS.md).
