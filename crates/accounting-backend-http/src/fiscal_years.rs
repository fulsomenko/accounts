use crate::conversions::{close_year_dto, decode_all, NO_QUERY};
use crate::HttpBackend;
use accounting_api::{AuditEventDto, CreateFiscalYearRequest, FiscalYearDto, PostedVoucherDto};
use accounting_backend::{CloseYearRequest, FiscalYearStore, PostingMeta};
use accounting_core::AccountingResult;
use accounting_domain::period::FiscalYear;
use accounting_domain::voucher::PostedVoucher;
use accounting_domain::{AuditEvent, FiscalYearId};
use async_trait::async_trait;
use reqwest::Method;

#[async_trait]
impl FiscalYearStore for HttpBackend {
    async fn list_fiscal_years(&self) -> AccountingResult<Vec<FiscalYear>> {
        let dtos: Vec<FiscalYearDto> = self.get_list("/v1/fiscal-years", &NO_QUERY).await?;
        Ok(dtos.into_iter().map(FiscalYear::from).collect())
    }

    async fn get_fiscal_year(&self, id: FiscalYearId) -> AccountingResult<Option<FiscalYear>> {
        let dto: Option<FiscalYearDto> = self.get_opt(&format!("/v1/fiscal-years/{id}")).await?;
        Ok(dto.map(FiscalYear::from))
    }

    async fn create_fiscal_year(
        &self,
        year: FiscalYear,
        event: AuditEvent,
    ) -> AccountingResult<()> {
        let body = CreateFiscalYearRequest {
            fiscal_year: FiscalYearDto::from(&year),
            audit: AuditEventDto::from(&event),
        };
        self.send_unit(Method::POST, "/v1/fiscal-years", &body)
            .await
    }

    async fn close_year(
        &self,
        request: CloseYearRequest,
        meta: PostingMeta<'_>,
    ) -> AccountingResult<Vec<PostedVoucher>> {
        let body = close_year_dto(&request, meta.posted_by);
        let path = format!("/v1/fiscal-years/{}/close", request.year);
        let dtos: Vec<PostedVoucherDto> = self.send_json(Method::POST, &path, &body).await?;
        decode_all(dtos)
    }
}
