use super::dto::{DraftVoucherDto, PostedVoucherDto, VoucherLineDto, VoucherNumberDto};
use accounting_core::AccountingError;
use accounting_domain::voucher::{
    DraftVoucher, DraftVoucherRecord, PostedVoucher, PostedVoucherRecord, VoucherLine,
    VoucherNumber,
};
use accounting_domain::{AccountNumber, FiscalYearId, SeriesCode, VoucherId};

impl From<&VoucherLine> for VoucherLineDto {
    fn from(l: &VoucherLine) -> Self {
        VoucherLineDto {
            account: l.account.get(),
            debit: l.debit,
            credit: l.credit,
            description: l.description.clone(),
            vat_code: l.vat_code.map(Into::into),
        }
    }
}

impl TryFrom<VoucherLineDto> for VoucherLine {
    type Error = AccountingError;

    fn try_from(dto: VoucherLineDto) -> Result<Self, Self::Error> {
        Ok(VoucherLine {
            account: AccountNumber::new(dto.account)?,
            debit: dto.debit,
            credit: dto.credit,
            description: dto.description,
            vat_code: dto.vat_code.map(Into::into),
        })
    }
}

impl From<&VoucherNumber> for VoucherNumberDto {
    fn from(n: &VoucherNumber) -> Self {
        VoucherNumberDto {
            series: n.series.to_string(),
            fiscal_year_id: n.year.as_uuid(),
            seq: n.seq,
            display: n.to_string(),
        }
    }
}

impl TryFrom<VoucherNumberDto> for VoucherNumber {
    type Error = AccountingError;

    fn try_from(dto: VoucherNumberDto) -> Result<Self, Self::Error> {
        Ok(VoucherNumber {
            series: SeriesCode::new(&dto.series)?,
            year: FiscalYearId::from(dto.fiscal_year_id),
            seq: dto.seq,
        })
    }
}

fn lines_to_dto(lines: &[VoucherLine]) -> Vec<VoucherLineDto> {
    lines.iter().map(VoucherLineDto::from).collect()
}

fn lines_from_dto(lines: Vec<VoucherLineDto>) -> Result<Vec<VoucherLine>, AccountingError> {
    lines.into_iter().map(VoucherLine::try_from).collect()
}

impl From<&DraftVoucher> for DraftVoucherDto {
    fn from(d: &DraftVoucher) -> Self {
        DraftVoucherDto {
            id: d.id.as_uuid(),
            series: d.series.to_string(),
            date: d.date,
            description: d.description.clone(),
            lines: lines_to_dto(&d.lines),
            underlag: d.underlag.clone(),
            created_at: d.created_at,
            storno_of: d.storno_of().map(|id| id.as_uuid()),
        }
    }
}

impl TryFrom<DraftVoucherDto> for DraftVoucher {
    type Error = AccountingError;

    fn try_from(dto: DraftVoucherDto) -> Result<Self, Self::Error> {
        let record = DraftVoucherRecord {
            id: VoucherId::from(dto.id),
            series: SeriesCode::new(&dto.series)?,
            date: dto.date,
            description: dto.description,
            lines: lines_from_dto(dto.lines)?,
            underlag: dto.underlag,
            created_at: dto.created_at,
            storno_of: dto.storno_of.map(VoucherId::from),
        };
        Ok(DraftVoucher::try_from(record)?)
    }
}

impl From<&PostedVoucher> for PostedVoucherDto {
    fn from(v: &PostedVoucher) -> Self {
        PostedVoucherDto {
            id: v.id().as_uuid(),
            number: v.number().into(),
            date: v.date(),
            registered_at: v.registered_at(),
            description: v.description().to_string(),
            lines: lines_to_dto(v.lines()),
            underlag: v.underlag().to_vec(),
            storno_of: v.storno_of().map(|id| id.as_uuid()),
            stornoed_by: v.stornoed_by().map(|id| id.as_uuid()),
            posted_by: v.posted_by().to_string(),
        }
    }
}

impl TryFrom<PostedVoucherDto> for PostedVoucher {
    type Error = AccountingError;

    fn try_from(dto: PostedVoucherDto) -> Result<Self, Self::Error> {
        let record = PostedVoucherRecord {
            id: VoucherId::from(dto.id),
            number: dto.number.try_into()?,
            date: dto.date,
            registered_at: dto.registered_at,
            description: dto.description,
            lines: lines_from_dto(dto.lines)?,
            underlag: dto.underlag,
            storno_of: dto.storno_of.map(VoucherId::from),
            stornoed_by: dto.stornoed_by.map(VoucherId::from),
            posted_by: dto.posted_by,
        };
        Ok(PostedVoucher::try_from(record)?)
    }
}

#[cfg(test)]
#[path = "conversions_tests.rs"]
mod tests;
