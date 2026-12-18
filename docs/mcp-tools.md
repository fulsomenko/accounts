# MCP tool reference

The server uses `rmcp` 0.11 with stdio transport. Run it with the locator as
argument (or `ACCOUNTING_DATA`):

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

`list_accounts` and `get_account_balance` return balances in the presented
sign (equity, liabilities and revenue positive); `saldobalans` keeps the
internal debit minus credit sign.

The tool table is pinned by `tests/tool_list_pin.rs` — every tool is called
through a duplex rmcp client.
