use super::super::amount_wire;
use super::super::enums::VatCodeDto;
use accounting_domain::Amount;
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct VoucherLineDto {
    pub account: u16,
    #[serde(with = "amount_wire")]
    #[cfg_attr(feature = "schemars", schemars(with = "String"))]
    pub debit: Amount,
    #[serde(with = "amount_wire")]
    #[cfg_attr(feature = "schemars", schemars(with = "String"))]
    pub credit: Amount,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub vat_code: Option<VatCodeDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct VoucherNumberDto {
    pub series: String,
    pub fiscal_year_id: Uuid,
    pub seq: u32,
    /// The readable form, e.g. "A1". Output convenience; ignored on input.
    #[serde(default)]
    pub display: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct DraftVoucherDto {
    pub id: Uuid,
    pub series: String,
    pub date: NaiveDate,
    pub description: String,
    pub lines: Vec<VoucherLineDto>,
    #[serde(default)]
    pub underlag: Vec<String>,
    pub created_at: DateTime<Utc>,
    #[serde(default)]
    pub storno_of: Option<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct PostedVoucherDto {
    pub id: Uuid,
    pub number: VoucherNumberDto,
    pub date: NaiveDate,
    pub registered_at: DateTime<Utc>,
    pub description: String,
    pub lines: Vec<VoucherLineDto>,
    pub underlag: Vec<String>,
    pub storno_of: Option<Uuid>,
    pub stornoed_by: Option<Uuid>,
    pub posted_by: String,
}
