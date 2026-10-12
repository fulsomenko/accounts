use rmcp::schemars;
use serde::Deserialize;

macro_rules! request {
    ($(#[$meta:meta])* $name:ident { $($(#[$fmeta:meta])* $field:ident : $ty:ty),* $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Deserialize, schemars::JsonSchema)]
        pub struct $name { $($(#[$fmeta])* pub $field: $ty,)* }
    };
}

request!(
    /// Tool input for `list_accounts`.
    ListAccountsRequest {
        #[schemars(description = "Include deactivated accounts (default false)")]
        include_inactive: Option<bool>,
    }
);

request!(
    /// Tool input for `get_account_balance`.
    GetAccountBalanceRequest {
        #[schemars(description = "BAS account number (1000-8999)")]
        account: u16,
        #[schemars(description = "Balance as of this date (YYYY-MM-DD); default: today's fiscal year position")]
        as_of: Option<String>,
    }
);

request!(
    /// Tool input for `create_account`.
    CreateAccountRequest {
        #[schemars(description = "BAS account number (1000-8999); the class is derived from it")]
        number: u16,
        #[schemars(description = "Account name")]
        name: String,
        #[schemars(description = "SRU code for the tax declaration, optional")]
        sru_code: Option<String>,
        #[schemars(description = "Momsdeklaration box (ruta) as two digits, e.g. 48; default: the BAS default")]
        vat_box: Option<String>,
    }
);

request!(
    /// Tool input for `deactivate_account`.
    DeactivateAccountRequest {
        #[schemars(description = "BAS account number to deactivate")]
        number: u16,
    }
);

request!(
    /// Tool input for `update_settings`.
    UpdateSettingsRequest {
        #[schemars(description = "Company name")]
        name: Option<String>,
        #[schemars(description = "Organisationsnummer, e.g. 556677-8899")]
        org_number: Option<String>,
        #[schemars(description = "VAT filing period: monthly, quarterly, yearly or none (momsbefriad)")]
        vat_period: Option<String>,
        #[schemars(description = "Default voucher series, e.g. A")]
        default_series: Option<String>,
    }
);

request!(
    /// Tool input for `lock_period`.
    LockPeriodRequest {
        #[schemars(description = "Lock every date up to and including this date (YYYY-MM-DD); only moves forward")]
        through: String,
    }
);

request!(
    /// Tool input for `create_fiscal_year`.
    CreateFiscalYearRequest {
        #[schemars(description = "First day of the fiscal year (YYYY-MM-DD)")]
        start: String,
        #[schemars(description = "Last day of the fiscal year (YYYY-MM-DD)")]
        end: String,
    }
);

request!(
    /// Tool input for `close_fiscal_year`.
    CloseFiscalYearRequest {
        #[schemars(description = "Fiscal year UUID (from list_fiscal_years)")]
        fiscal_year_id: String,
        #[schemars(description = "Income tax to book on 8910/2510 as a decimal string, optional")]
        tax_amount: Option<String>,
        #[schemars(description = "Must be true: closing a fiscal year cannot be undone")]
        confirm_irreversible: bool,
    }
);

request!(
    /// One voucher line of a draft.
    LineParam {
        #[schemars(description = "BAS account number")]
        account: u16,
        #[schemars(description = "Debit amount as a decimal string; omit for credit lines")]
        debit: Option<String>,
        #[schemars(description = "Credit amount as a decimal string; omit for debit lines")]
        credit: Option<String>,
        #[schemars(description = "Line text")]
        description: Option<String>,
        #[schemars(description = "VAT code: out25, out12, out6, in, rc_eu_goods, rc_eu_services, rc_services_outside_eu, rc_domestic, import, sale_eu_goods, sale_eu_services, sale_export, sale_services_outside_eu, sale_rc_domestic, sale_exempt or none")]
        vat_code: Option<String>,
    }
);

request!(
    /// Tool input for `create_draft`.
    CreateDraftRequest {
        #[schemars(description = "Voucher date (YYYY-MM-DD)")]
        date: String,
        #[schemars(description = "Voucher text")]
        description: String,
        #[schemars(description = "Voucher lines; total debit must equal total credit")]
        lines: Vec<LineParam>,
        #[schemars(description = "References to source documents (underlag), optional")]
        underlag: Option<Vec<String>>,
    }
);

request!(
    /// Tool input for `update_draft`.
    UpdateDraftRequest {
        #[schemars(description = "Draft voucher UUID")]
        draft_id: String,
        #[schemars(description = "Voucher date (YYYY-MM-DD)")]
        date: String,
        #[schemars(description = "Voucher text")]
        description: String,
        #[schemars(description = "Voucher lines; replaces the existing lines")]
        lines: Vec<LineParam>,
        #[schemars(description = "References to source documents (underlag), optional")]
        underlag: Option<Vec<String>>,
    }
);

request!(
    /// Tool input for `delete_draft`.
    DeleteDraftRequest {
        #[schemars(description = "Draft voucher UUID")]
        draft_id: String,
    }
);

request!(
    /// Tool input for `post_draft`.
    PostDraftRequest {
        #[schemars(description = "Draft voucher UUID")]
        draft_id: String,
        #[schemars(description = "Who is posting; recorded in the audit trail (default: mcp)")]
        posted_by: Option<String>,
    }
);

request!(
    /// Tool input for `record_voucher`.
    RecordVoucherRequest {
        #[schemars(description = "Voucher date (YYYY-MM-DD)")]
        date: String,
        #[schemars(description = "Voucher text")]
        description: String,
        #[schemars(description = "Voucher lines; total debit must equal total credit")]
        lines: Vec<LineParam>,
        #[schemars(description = "References to source documents (underlag), optional")]
        underlag: Option<Vec<String>>,
        #[schemars(description = "Who is posting; recorded in the audit trail (default: mcp)")]
        posted_by: Option<String>,
    }
);

request!(
    /// Tool input for `storno_voucher`.
    StornoVoucherRequest {
        #[schemars(description = "UUID of the posted voucher to reverse")]
        voucher_id: String,
        #[schemars(description = "Date of the reversal voucher (YYYY-MM-DD)")]
        date: String,
        #[schemars(description = "Who is posting; recorded in the audit trail (default: mcp)")]
        posted_by: Option<String>,
    }
);

request!(
    /// Tool input for `list_vouchers`.
    ListVouchersRequest {
        #[schemars(description = "Only this fiscal year (UUID)")]
        fiscal_year_id: Option<String>,
        #[schemars(description = "Only this voucher series, e.g. A")]
        series: Option<String>,
        #[schemars(description = "Earliest voucher date (YYYY-MM-DD), inclusive")]
        from: Option<String>,
        #[schemars(description = "Latest voucher date (YYYY-MM-DD), inclusive")]
        to: Option<String>,
        #[schemars(description = "Only vouchers with a line on this account")]
        account: Option<u16>,
    }
);

request!(
    /// Tool input for `get_voucher`.
    GetVoucherRequest {
        #[schemars(description = "Posted voucher UUID")]
        voucher_id: String,
    }
);

request!(
    /// Tool input for the reports that cover one fiscal year.
    FiscalYearRequest {
        #[schemars(description = "Fiscal year UUID (from list_fiscal_years)")]
        fiscal_year_id: String,
    }
);

request!(
    /// Tool input for `balansrakning`.
    BalansrakningRequest {
        #[schemars(description = "Balance sheet date (YYYY-MM-DD)")]
        as_of: String,
    }
);

request!(
    /// Tool input for `huvudbok`.
    HuvudbokRequest {
        #[schemars(description = "BAS account number")]
        account: u16,
        #[schemars(description = "First day (YYYY-MM-DD)")]
        from: String,
        #[schemars(description = "Last day (YYYY-MM-DD)")]
        to: String,
    }
);

request!(
    /// Tool input for `grundbok`.
    GrundbokRequest {
        #[schemars(description = "First day (YYYY-MM-DD)")]
        from: String,
        #[schemars(description = "Last day (YYYY-MM-DD)")]
        to: String,
    }
);

request!(
    /// Tool input for `verifikationslista`.
    VerifikationslistaRequest {
        #[schemars(description = "Fiscal year UUID (from list_fiscal_years)")]
        fiscal_year_id: String,
        #[schemars(description = "Only this voucher series, e.g. A")]
        series: Option<String>,
    }
);

request!(
    /// Tool input for `list_audit_events`.
    ListAuditEventsRequest {
        #[schemars(description = "Earliest day (YYYY-MM-DD, 00:00 UTC), inclusive")]
        from: Option<String>,
        #[schemars(description = "Latest day (YYYY-MM-DD, through 23:59:59 UTC), inclusive")]
        to: Option<String>,
        #[schemars(description = "Return only the most recent N events, still oldest first")]
        limit: Option<usize>,
    }
);

request!(
    /// Tool input for `vat_report`.
    DateRangeRequest {
        #[schemars(description = "Period start date (YYYY-MM-DD)")]
        start: String,
        #[schemars(description = "Period end date (YYYY-MM-DD)")]
        end: String,
    }
);

request!(
    /// Tool input for `moms_report` and `create_moms_settlement_draft`.
    MomsReportRequest {
        #[schemars(
            description = "VAT period: YYYY-MM for monthly filers, YYYY-Qn for quarterly, YYYY for yearly (the fiscal year ending in YYYY)"
        )]
        period: String,
    }
);
