mod v1;

pub use v1::*;

#[cfg(all(test, feature = "schemars"))]
mod schema_tests {
    use super::*;
    use schemars::schema_for;

    macro_rules! schemas {
        ($($ty:ty),+ $(,)?) => {
            $(assert!(serde_json::to_value(schema_for!($ty)).is_ok());)+
        };
    }

    #[test]
    fn test_every_dto_derives_json_schema() {
        schemas!(
            AccountDto,
            AccountInputDto,
            CreateAccountRequest,
            SeedChartRequest,
            SeedChartResponse,
            SetAccountActiveRequest,
            SettingsDto,
            UpdateSettingsRequest,
            FiscalYearDto,
            CreateFiscalYearRequest,
            CloseYearRequest,
            VoucherLineDto,
            VoucherNumberDto,
            DraftVoucherDto,
            PostedVoucherDto,
            PostMetaDto,
            SaveDraftRequest,
            DeleteDraftRequest,
            PostVoucherRequest,
            PostDraftRequest,
            StornoRequest,
            AuditEventDto,
            AuditKindDto,
            HealthResponse,
            ErrorCode,
            ApiError,
        );
    }

    #[test]
    fn test_every_query_and_enum_derives_json_schema() {
        schemas!(
            VoucherQuery,
            AuditQuery,
            YearQuery,
            RangeQuery,
            AsOfQuery,
            HuvudbokQuery,
            VerifikationslistaQuery,
            VatCodeDto,
            MomsRutaDto,
            VatPeriodDto,
            FiscalYearStatusDto,
            RrSectionDto,
            AccountClassDto,
        );
    }

    #[test]
    fn test_every_report_derives_json_schema() {
        schemas!(
            DateRangeDto,
            SaldobalansDto,
            SaldobalansRowDto,
            HuvudbokDto,
            HuvudbokRowDto,
            GrundbokDto,
            BalancesDto,
            BalanceRowDto,
            StatementLineDto,
            RrBlockDto,
            ResultatrakningDto,
            BalansrakningDto,
            MomsdeklarationDto,
            MomsBoxDto,
            VatAccountMovementDto,
        );
    }
}
