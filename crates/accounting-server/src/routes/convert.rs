use accounting_api::{AuditQuery, CloseYearRequest as CloseYearDto, VoucherQuery};
use accounting_backend::{AuditFilter, CloseYearRequest, PostedFilter};
use accounting_core::AccountingResult;
use accounting_domain::reports::DateRange;
use accounting_domain::voucher::DraftVoucher;
use accounting_domain::{AccountNumber, FiscalYearId, SeriesCode};
use chrono::NaiveDate;
use uuid::Uuid;

pub fn posted_filter_from_query(q: VoucherQuery) -> AccountingResult<PostedFilter> {
    Ok(PostedFilter {
        year: q.fiscal_year_id.map(FiscalYearId::from),
        series: q.series.as_deref().map(SeriesCode::new).transpose()?,
        from: q.from,
        to: q.to,
        account: q.account.map(AccountNumber::new).transpose()?,
    })
}

pub fn audit_filter_from_query(q: AuditQuery) -> AuditFilter {
    AuditFilter {
        from: q.from,
        to: q.to,
        limit: q.limit,
    }
}

/// The port request plus the `posted_by` carried by the DTO's meta.
pub fn close_request_from_dto(
    year: Uuid,
    dto: CloseYearDto,
) -> AccountingResult<(CloseYearRequest, String)> {
    let closing = dto
        .closing
        .into_iter()
        .map(DraftVoucher::try_from)
        .collect::<Result<Vec<_>, _>>()?;
    let request = CloseYearRequest {
        year: FiscalYearId::from(year),
        closing,
        expected_posted_count: dto.expected_posted_count,
    };
    Ok((request, dto.meta.posted_by))
}

pub fn date_range(from: NaiveDate, to: NaiveDate) -> AccountingResult<DateRange> {
    Ok(DateRange::new(from, to)?)
}
