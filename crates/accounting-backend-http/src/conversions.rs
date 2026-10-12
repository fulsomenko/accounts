use accounting_api::{
    AccountDto, AccountInputDto, AuditQuery, CloseYearRequest as CloseYearDto, DraftVoucherDto,
    PostMetaDto, VoucherQuery,
};
use accounting_backend::{AuditFilter, CloseYearRequest, PostedFilter};
use accounting_core::{AccountingError, AccountingResult};
use accounting_domain::chart::Account;

pub(crate) const NO_QUERY: [(&str, &str); 0] = [];

pub(crate) fn account_input(account: &Account) -> AccountInputDto {
    let dto = AccountDto::from(account);
    AccountInputDto {
        number: dto.number,
        name: dto.name,
        sru_code: dto.sru_code,
        vat_box: dto.vat_box,
        active: dto.active,
    }
}

pub(crate) fn account_from_dto(dto: AccountDto) -> AccountingResult<Account> {
    Account::try_from(AccountInputDto {
        number: dto.number,
        name: dto.name,
        sru_code: dto.sru_code,
        vat_box: dto.vat_box,
        active: dto.active,
    })
}

pub(crate) fn decode_all<D, T>(dtos: Vec<D>) -> AccountingResult<Vec<T>>
where
    T: TryFrom<D, Error = AccountingError>,
{
    dtos.into_iter().map(T::try_from).collect()
}

pub(crate) fn voucher_query(filter: &PostedFilter) -> VoucherQuery {
    VoucherQuery {
        fiscal_year_id: filter.year.map(|y| y.as_uuid()),
        series: filter.series.as_ref().map(|s| s.to_string()),
        from: filter.from,
        to: filter.to,
        account: filter.account.map(|a| a.get()),
    }
}

pub(crate) fn audit_query(filter: &AuditFilter) -> AuditQuery {
    AuditQuery {
        from: filter.from,
        to: filter.to,
        limit: filter.limit,
    }
}

pub(crate) fn close_year_dto(request: &CloseYearRequest, posted_by: &str) -> CloseYearDto {
    CloseYearDto {
        closing: request.closing.iter().map(DraftVoucherDto::from).collect(),
        expected_posted_count: request.expected_posted_count,
        meta: PostMetaDto {
            posted_by: posted_by.to_string(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use accounting_domain::{AccountNumber, FiscalYearId, SeriesCode};
    use chrono::NaiveDate;

    #[test]
    fn test_voucher_query_carries_every_filter_field() {
        let year = FiscalYearId::from(uuid::Uuid::from_u128(5));
        let filter = PostedFilter {
            year: Some(year),
            series: Some(SeriesCode::new("B").unwrap()),
            from: NaiveDate::from_ymd_opt(2026, 1, 1),
            to: NaiveDate::from_ymd_opt(2026, 3, 31),
            account: Some(AccountNumber::new(1930).unwrap()),
        };
        let q = voucher_query(&filter);
        assert_eq!(q.fiscal_year_id, Some(year.as_uuid()));
        assert_eq!(q.series.as_deref(), Some("B"));
        assert_eq!((q.from, q.to), (filter.from, filter.to));
        assert_eq!(q.account, Some(1930));
    }

    #[test]
    fn test_account_input_round_trips_through_account_dto() {
        let account = Account::new(AccountNumber::new(2641).unwrap(), "Ingående moms").unwrap();
        let back = account_from_dto(AccountDto::from(&account)).unwrap();
        assert_eq!(back, account);
        assert_eq!(Account::try_from(account_input(&account)).unwrap(), account);
    }
}
