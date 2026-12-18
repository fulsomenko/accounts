# TUI reference

Ratatui app over `Arc<AccountingContext>`; state refreshes from the
`Invalidation` every mutation returns, and errors show in a footer status
line. Display logic lives in pure view models under `src/views/` (a
`ReportTable` of strings), tested without a terminal.

## Flags

- `--data <locator>` — a `.sqlite`/`.db` path or `memory:`; env
  `ACCOUNTING_DATA`
- `--actor <name>` — recorded as `posted_by`; env `ACCOUNTING_ACTOR`;
  default `tui`

## Navigation

Tabs: `1` Konton, `2` Verifikationer, `3` Rapporter, `4` Räkenskapsår;
`q` quits; `?` opens a help popup listing the keys of the active view (typed
as text while editing a form field). Keybindings live in `src/keymap.rs`;
the footer is generated from it and `test_every_hint_is_handled_by_its_reducer`
pins each hint to its reducer.

| View | Keys |
|---|---|
| Konton | `j/k` scroll, `Enter` huvudbok for the selected account |
| Huvudbok | `j/k` scroll, `[`/`]` previous/next fiscal year, `d` custom range (`YYYY-MM-DD..YYYY-MM-DD`), `Esc` back |
| Rapporter | `Tab`/`BackTab` next/previous report (Saldobalans, Resultaträkning, Balansräkning, Moms), `j/k` scroll, `[`/`]` previous/next fiscal year, as-of year or VAT period, `Esc` back |
| Balansräkning | as Rapporter, plus `d` custom as-of date (`YYYY-MM-DD`) |
| Räkenskapsår | `j/k` scroll; read-only list with status and `locked_through` |
| Verifikationer | `j/k` scroll, `n` starts a voucher form, `Enter`/`e` resumes a draft, `P` posts the selected draft, `Ctrl-S` in the form saves a draft (it never posts) |

## Voucher form

`j`/`k`/`Tab` move between fields (date, description, underlag, then
account, D/C, amount and VAT code per line), `i`/`Enter`/`Space` edit a
field, `Space` toggles D/C or cycles the VAT code, `+`/`-` add or remove a
line (Normal mode only; Insert mode types them), `Ctrl-S` saves the draft,
`Esc` leaves Insert mode and then the form. `,` is stored as the decimal
point. Voucher list: `n` new, `Enter` edit draft, `P` post draft, `D`
delete draft, `S` storno a posted voucher.
