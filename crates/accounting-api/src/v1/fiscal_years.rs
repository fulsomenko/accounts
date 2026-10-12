use super::audit::AuditEventDto;
use super::enums::FiscalYearStatusDto;
use super::vouchers::{DraftVoucherDto, PostMetaDto};
use accounting_domain::period::FiscalYear;
use accounting_domain::FiscalYearId;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct FiscalYearDto {
    pub id: Uuid,
    pub start: NaiveDate,
    pub end: NaiveDate,
    pub status: FiscalYearStatusDto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct CreateFiscalYearRequest {
    pub fiscal_year: FiscalYearDto,
    pub audit: AuditEventDto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct CloseYearRequest {
    pub closing: Vec<DraftVoucherDto>,
    pub expected_posted_count: usize,
    pub meta: PostMetaDto,
}

impl From<&FiscalYear> for FiscalYearDto {
    fn from(y: &FiscalYear) -> Self {
        FiscalYearDto {
            id: y.id().as_uuid(),
            start: y.start(),
            end: y.end(),
            status: y.status().into(),
        }
    }
}

impl From<FiscalYearDto> for FiscalYear {
    fn from(dto: FiscalYearDto) -> Self {
        FiscalYear::restore(
            FiscalYearId::from(dto.id),
            dto.start,
            dto.end,
            dto.status.into(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fiscal_year_dto_round_trips() {
        let dto = FiscalYearDto {
            id: Uuid::from_u128(7),
            start: NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
            end: NaiveDate::from_ymd_opt(2024, 12, 31).unwrap(),
            status: FiscalYearStatusDto::Closed,
        };
        let year = FiscalYear::from(dto.clone());
        assert!(!year.is_open());
        assert_eq!(FiscalYearDto::from(&year), dto);
        let json = serde_json::to_string(&dto).unwrap();
        assert_eq!(serde_json::from_str::<FiscalYearDto>(&json).unwrap(), dto);
    }
}
