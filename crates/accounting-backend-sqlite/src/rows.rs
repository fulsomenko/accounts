use crate::convert::{corrupt, p_amount, p_date, p_enum, p_seq, p_status, p_ts, p_uuid, p_vat_box};
use accounting_backend::StorageResult;
use accounting_domain::chart::Account;
use accounting_domain::period::FiscalYear;
use accounting_domain::voucher::{
    DraftVoucher, DraftVoucherRecord, PostedVoucher, PostedVoucherRecord, VoucherLine,
    VoucherNumber,
};
use accounting_domain::{
    AccountNumber, AuditEvent, AuditEventId, AuditKind, CompanySettings, FiscalYearId, OrgNumber,
    SeriesCode, SruCode, VoucherId,
};

/// id, fiscal_year_id, series, seq, date, registered_at, description, underlag_json, storno_of, stornoed_by, posted_by
pub(crate) type VoucherRow = (
    String,
    String,
    String,
    i64,
    String,
    String,
    String,
    String,
    Option<String>,
    Option<String>,
    String,
);
/// account, debit_ore, credit_ore, description, vat_code
pub(crate) type LineRow = (i64, i64, i64, Option<String>, Option<String>);
/// number, name, sru_code, vat_box, active
pub(crate) type AccountRow = (i64, String, Option<i64>, Option<i64>, bool);
/// id, series, date, description, underlag_json, created_at, storno_of
pub(crate) type DraftRow = (
    String,
    String,
    String,
    String,
    String,
    String,
    Option<String>,
);
/// name, org_number, vat_period, locked_through, default_series
pub(crate) type SettingsRow = (String, String, Option<String>, Option<String>, String);
/// id, start_date, end_date, status
pub(crate) type YearRow = (String, String, String, String);
/// id, at, actor, payload_json
pub(crate) type AuditRow = (String, String, String, String);

pub(crate) fn p_account(n: i64) -> StorageResult<AccountNumber> {
    u16::try_from(n)
        .ok()
        .and_then(|v| AccountNumber::new(v).ok())
        .ok_or_else(|| corrupt("account number", n))
}

fn p_voucher_id(s: &str) -> StorageResult<VoucherId> {
    p_uuid(s).map(VoucherId::from)
}

fn p_underlag(json: &str) -> StorageResult<Vec<String>> {
    serde_json::from_str(json).map_err(|e| corrupt("underlag", e))
}

fn p_series(s: &str) -> StorageResult<SeriesCode> {
    SeriesCode::new(s).map_err(|e| corrupt("series", e))
}

pub(crate) fn line_from_row(row: LineRow) -> StorageResult<VoucherLine> {
    let (account, debit, credit, description, vat_code) = row;
    Ok(VoucherLine {
        account: p_account(account)?,
        debit: p_amount(debit),
        credit: p_amount(credit),
        description,
        vat_code: vat_code.map(|c| p_enum(&c, "vat_code")).transpose()?,
    })
}

pub(crate) fn account_from_row(row: AccountRow) -> StorageResult<Account> {
    let (number, name, sru, vat_box, active) = row;
    let sru_code = sru
        .map(|c| {
            u16::try_from(c)
                .ok()
                .and_then(|v| SruCode::new(v).ok())
                .ok_or_else(|| corrupt("sru_code", c))
        })
        .transpose()?;
    Ok(Account {
        number: p_account(number)?,
        name,
        sru_code,
        vat_box: p_vat_box(vat_box)?,
        active,
    })
}

pub(crate) fn posted_from_rows(
    head: VoucherRow,
    lines: Vec<VoucherLine>,
) -> StorageResult<PostedVoucher> {
    let (id, year, series, seq, date, at, description, underlag, storno_of, stornoed_by, by) = head;
    let record = PostedVoucherRecord {
        id: p_voucher_id(&id)?,
        number: VoucherNumber {
            series: p_series(&series)?,
            year: FiscalYearId::from(p_uuid(&year)?),
            seq: p_seq(seq)?,
        },
        date: p_date(&date)?,
        registered_at: p_ts(&at)?,
        description,
        lines,
        underlag: p_underlag(&underlag)?,
        storno_of: storno_of.as_deref().map(p_voucher_id).transpose()?,
        stornoed_by: stornoed_by.as_deref().map(p_voucher_id).transpose()?,
        posted_by: by,
    };
    PostedVoucher::try_from(record).map_err(|e| corrupt(&format!("voucher {id}"), e))
}

pub(crate) fn draft_from_rows(
    head: DraftRow,
    lines: Vec<VoucherLine>,
) -> StorageResult<DraftVoucher> {
    let (id, series, date, description, underlag, created_at, storno_of) = head;
    let record = DraftVoucherRecord {
        id: p_voucher_id(&id)?,
        series: p_series(&series)?,
        date: p_date(&date)?,
        description,
        lines,
        underlag: p_underlag(&underlag)?,
        created_at: p_ts(&created_at)?,
        storno_of: storno_of.as_deref().map(p_voucher_id).transpose()?,
    };
    DraftVoucher::try_from(record).map_err(|e| corrupt(&format!("draft {id}"), e))
}

pub(crate) fn settings_from_row(row: SettingsRow) -> StorageResult<CompanySettings> {
    let (name, org, vat_period, locked, series) = row;
    Ok(CompanySettings::restore(
        name,
        OrgNumber::parse(&org).map_err(|e| corrupt("org_number", e))?,
        vat_period.map(|v| p_enum(&v, "vat_period")).transpose()?,
        p_series(&series)?,
        locked.as_deref().map(p_date).transpose()?,
    ))
}

pub(crate) fn year_from_row(row: YearRow) -> StorageResult<FiscalYear> {
    let (id, start, end, status) = row;
    Ok(FiscalYear::restore(
        FiscalYearId::from(p_uuid(&id)?),
        p_date(&start)?,
        p_date(&end)?,
        p_status(&status)?,
    ))
}

pub(crate) fn audit_from_row(row: AuditRow) -> StorageResult<AuditEvent> {
    let (id, at, actor, payload) = row;
    let kind: AuditKind =
        serde_json::from_str(&payload).map_err(|e| corrupt("audit payload", e))?;
    Ok(AuditEvent {
        id: AuditEventId::from(p_uuid(&id)?),
        at: p_ts(&at)?,
        actor,
        kind,
    })
}
