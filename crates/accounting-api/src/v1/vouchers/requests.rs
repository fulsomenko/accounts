use super::super::audit::AuditEventDto;
use super::dto::DraftVoucherDto;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

/// The wire half of the posting meta: only `posted_by` travels.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct PostMetaDto {
    pub posted_by: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct SaveDraftRequest {
    pub draft: DraftVoucherDto,
    pub audit: AuditEventDto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct DeleteDraftRequest {
    pub audit: AuditEventDto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct PostVoucherRequest {
    pub draft: DraftVoucherDto,
    pub meta: PostMetaDto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct PostDraftRequest {
    pub posted_by: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct StornoRequest {
    pub date: NaiveDate,
    pub posted_by: String,
}
