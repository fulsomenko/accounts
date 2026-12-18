# Scripting contract

## JSON envelope

`--json` prints a one-line envelope on stdout. Amounts are strings, never floats.

On success (stdout):

```json
{"success":true,"api_version":"v1","data":{"account":{"number":1930,"name":"Företagskonto","class":"asset","sru_code":null,"vat_box":null,"active":true},"balance":"0.00"}}
```

On failure (stderr):

```json
{"success":false,"api_version":"v1","error":{"code":"NOT_FOUND","message":"..."}}
```

Without `--json`, stderr is `Error: <message>`.

## Exit codes

| Exit code | Meaning |
|---|---|
| 0 | success (also `--help`, `--version`) |
| 1 | the books refused it: validation, not found, period locked (ApiError 4xx) |
| 2 | usage error: unknown subcommand, malformed date, line or voucher id (clap); the store is never opened |
| 3 | storage or IO failure: unopenable database, unreadable or unwritable file (ApiError 5xx) |
