use crate::conversions::{audit_query, decode_all};
use crate::HttpBackend;
use accounting_api::{AuditEventDto, SettingsDto, UpdateSettingsRequest};
use accounting_backend::{AuditFilter, AuditLog, SettingsStore};
use accounting_core::AccountingResult;
use accounting_domain::{AuditEvent, CompanySettings};
use async_trait::async_trait;
use reqwest::Method;

#[async_trait]
impl SettingsStore for HttpBackend {
    async fn get_settings(&self) -> AccountingResult<Option<CompanySettings>> {
        let dto: Option<SettingsDto> = self.get_opt("/v1/settings").await?;
        dto.map(CompanySettings::try_from).transpose()
    }

    async fn put_settings(
        &self,
        settings: CompanySettings,
        event: AuditEvent,
    ) -> AccountingResult<()> {
        let body = UpdateSettingsRequest {
            settings: SettingsDto::from(&settings),
            audit: AuditEventDto::from(&event),
        };
        self.send_unit(Method::PUT, "/v1/settings", &body).await
    }
}

#[async_trait]
impl AuditLog for HttpBackend {
    async fn list_audit(&self, filter: &AuditFilter) -> AccountingResult<Vec<AuditEvent>> {
        let dtos: Vec<AuditEventDto> = self
            .get_list("/v1/audit-events", &audit_query(filter))
            .await?;
        decode_all(dtos)
    }
}
