# CLI reference

Entry point: `src/main.rs` → `CliApp::run()`.

## Subcommands

- `init`
- `account {list,show,create,deactivate}`
- `voucher {list,show,post,create,storno,draft {update,delete},generate {accrual,depreciation}}`
- `report {saldobalans,balansrakning,resultatrakning,huvudbok,grundbok,verifikationslista}`
- `vat report` (legacy)
- `moms {report,settle}`
- `fiscal-year {create,list,lock}`
- `bokslut close --year YYYY [--tax AMOUNT]`
- `sie {export,import}`
- `settings {show,set}`
- `audit list [--from D] [--to D] [--limit N]`
- `ink2 export --year YYYY -o DIR --postnr NNNNN --postort ORT [--adress A] [--uppdragstagare ja|nej] [--revision ja|nej] [--adjust FIELD=AMOUNT]`
- `k2 render --year YYYY --verksamhet FILE --handelser FILE --styrelse NAME [--styrelse NAME] [-o FILE] [--anstallda N] [--anstallda-foregaende N] [--utdelning AMOUNT]`

Legacy hidden aliases: `journal`, `trial-balance`, `balance-sheet`,
`income-statement`.

## Global flags

- `--data <locator>` — a `.sqlite`/`.db` path or `memory:`; env
  `ACCOUNTING_DATA`; default `accounting.sqlite`
- `--by <name>` — recorded as `posted_by` and audit actor; env
  `ACCOUNTING_ACTOR`; default `cli`
- `--json` — one-line envelope on stdout; see [scripting.md](scripting.md)

## Notes

- `sie import FILE` stores numbered vouchers under their original series and
  number through `VoucherStore::import_posted` (atomic, gap-free per series
  and year), keeping regdatum and sign. SIE cannot carry three fields, so an
  imported voucher has no `storno_of`/`stornoed_by` link, no `underlag`, and
  no per-line `vat_code`. It works only against a local `.sqlite` or
  `memory:` locator — the HTTP backend does not support importing numbered
  vouchers.
- `ink2 export` writes `INFO.SRU` and `BLANKETTER.SRU` (ISO-8859-1, CRLF)
  for a closed year: INK2 page 1 draft, INK2R and INK2S aggregated from the
  balances through the account ranges in
  `accounting-domain/data/bas2026_ink2.csv` and the SKV field tables
  `ink2r_fields.csv`/`ink2s_fields.csv`. Tax adjustments are
  caller-supplied with `--adjust`; tax is not computed.
