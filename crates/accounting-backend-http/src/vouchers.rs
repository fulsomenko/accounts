use crate::conversions::{decode_all, voucher_query, NO_QUERY};
use crate::HttpBackend;
use accounting_api::{
    AuditEventDto, DeleteDraftRequest, DraftVoucherDto, PostMetaDto, PostVoucherRequest,
    PostedVoucherDto, SaveDraftRequest,
};
use accounting_backend::{ImportItem, PostedFilter, PostingMeta, StorageError, VoucherStore};
use accounting_core::AccountingResult;
use accounting_domain::voucher::{DraftVoucher, PostedVoucher};
use accounting_domain::{AuditEvent, VoucherId};
use async_trait::async_trait;
use reqwest::Method;

#[async_trait]
impl VoucherStore for HttpBackend {
    async fn save_draft(&self, draft: DraftVoucher, event: AuditEvent) -> AccountingResult<()> {
        let body = SaveDraftRequest {
            draft: DraftVoucherDto::from(&draft),
            audit: AuditEventDto::from(&event),
        };
        let path = format!("/v1/drafts/{}", draft.id);
        self.send_unit(Method::PUT, &path, &body).await
    }

    async fn get_draft(&self, id: VoucherId) -> AccountingResult<Option<DraftVoucher>> {
        let dto: Option<DraftVoucherDto> = self.get_opt(&format!("/v1/drafts/{id}")).await?;
        dto.map(DraftVoucher::try_from).transpose()
    }

    async fn list_drafts(&self) -> AccountingResult<Vec<DraftVoucher>> {
        let dtos: Vec<DraftVoucherDto> = self.get_list("/v1/drafts", &NO_QUERY).await?;
        decode_all(dtos)
    }

    async fn delete_draft(&self, id: VoucherId, event: AuditEvent) -> AccountingResult<()> {
        let body = DeleteDraftRequest {
            audit: AuditEventDto::from(&event),
        };
        let path = format!("/v1/drafts/{id}/delete");
        self.send_unit(Method::POST, &path, &body).await
    }

    async fn post_voucher(
        &self,
        draft: DraftVoucher,
        meta: PostingMeta<'_>,
    ) -> AccountingResult<PostedVoucher> {
        let body = PostVoucherRequest {
            draft: DraftVoucherDto::from(&draft),
            meta: PostMetaDto {
                posted_by: meta.posted_by.to_string(),
            },
        };
        let dto: PostedVoucherDto = self.send_json(Method::POST, "/v1/vouchers", &body).await?;
        PostedVoucher::try_from(dto)
    }

    /// missing-route: accounting-server has no route for SIE import in v1.
    async fn import_posted(
        &self,
        _items: Vec<ImportItem>,
        _meta: PostingMeta<'_>,
    ) -> AccountingResult<Vec<PostedVoucher>> {
        Err(StorageError::Unsupported("import_posted").into())
    }

    async fn get_posted(&self, id: VoucherId) -> AccountingResult<Option<PostedVoucher>> {
        let dto: Option<PostedVoucherDto> = self.get_opt(&format!("/v1/vouchers/{id}")).await?;
        dto.map(PostedVoucher::try_from).transpose()
    }

    async fn list_posted(&self, filter: &PostedFilter) -> AccountingResult<Vec<PostedVoucher>> {
        let dtos: Vec<PostedVoucherDto> = self
            .get_list("/v1/vouchers", &voucher_query(filter))
            .await?;
        decode_all(dtos)
    }
}
