use super::vouchers::VoucherNumberDto;
use accounting_core::AccountingError;
use accounting_domain::audit::{AuditEvent, AuditEventId, AuditKind};
use accounting_domain::voucher::VoucherNumber;
use accounting_domain::{AccountNumber, FiscalYearId, VoucherId};
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct AuditEventDto {
    pub id: Uuid,
    pub at: DateTime<Utc>,
    pub actor: String,
    pub kind: AuditKindDto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AuditKindDto {
    VoucherPosted { id: Uuid, number: VoucherNumberDto },
    VoucherStornoed { original: Uuid, storno: Uuid },
    VoucherImported { id: Uuid, number: VoucherNumberDto },
    DraftCreated { id: Uuid },
    DraftUpdated { id: Uuid },
    DraftDeleted { id: Uuid },
    PeriodLocked { through: NaiveDate },
    FiscalYearCreated { id: Uuid },
    YearClosed { id: Uuid },
    AccountCreated { number: u16 },
    AccountDeactivated { number: u16 },
    ChartSeeded { count: usize },
    SettingsChanged,
}

fn u(id: &VoucherId) -> Uuid {
    id.as_uuid()
}

fn acc(number: &AccountNumber) -> u16 {
    number.get()
}

impl From<&AuditKind> for AuditKindDto {
    fn from(kind: &AuditKind) -> Self {
        use AuditKind as K;
        match kind {
            K::VoucherPosted { id, number } => Self::VoucherPosted {
                id: u(id),
                number: number.into(),
            },
            K::VoucherStornoed { original, storno } => Self::VoucherStornoed {
                original: u(original),
                storno: u(storno),
            },
            K::VoucherImported { id, number } => Self::VoucherImported {
                id: u(id),
                number: number.into(),
            },
            K::DraftCreated { id } => Self::DraftCreated { id: u(id) },
            K::DraftUpdated { id } => Self::DraftUpdated { id: u(id) },
            K::DraftDeleted { id } => Self::DraftDeleted { id: u(id) },
            K::PeriodLocked { through } => Self::PeriodLocked { through: *through },
            K::FiscalYearCreated { id } => Self::FiscalYearCreated { id: id.as_uuid() },
            K::YearClosed { id } => Self::YearClosed { id: id.as_uuid() },
            K::AccountCreated { number } => Self::AccountCreated {
                number: acc(number),
            },
            K::AccountDeactivated { number } => Self::AccountDeactivated {
                number: acc(number),
            },
            K::ChartSeeded { count } => Self::ChartSeeded { count: *count },
            K::SettingsChanged => Self::SettingsChanged,
        }
    }
}

impl TryFrom<AuditKindDto> for AuditKind {
    type Error = AccountingError;

    fn try_from(dto: AuditKindDto) -> Result<Self, Self::Error> {
        use AuditKindDto as D;
        let (v, y) = (VoucherId::from, FiscalYearId::from);
        let (n, a) = (VoucherNumber::try_from, AccountNumber::new);
        Ok(match dto {
            D::VoucherPosted { id, number } => Self::VoucherPosted {
                id: v(id),
                number: n(number)?,
            },
            D::VoucherStornoed { original, storno } => Self::VoucherStornoed {
                original: v(original),
                storno: v(storno),
            },
            D::VoucherImported { id, number } => Self::VoucherImported {
                id: v(id),
                number: n(number)?,
            },
            D::DraftCreated { id } => Self::DraftCreated { id: v(id) },
            D::DraftUpdated { id } => Self::DraftUpdated { id: v(id) },
            D::DraftDeleted { id } => Self::DraftDeleted { id: v(id) },
            D::PeriodLocked { through } => Self::PeriodLocked { through },
            D::FiscalYearCreated { id } => Self::FiscalYearCreated { id: y(id) },
            D::YearClosed { id } => Self::YearClosed { id: y(id) },
            D::AccountCreated { number } => Self::AccountCreated { number: a(number)? },
            D::AccountDeactivated { number } => Self::AccountDeactivated { number: a(number)? },
            D::ChartSeeded { count } => Self::ChartSeeded { count },
            D::SettingsChanged => Self::SettingsChanged,
        })
    }
}

impl From<&AuditEvent> for AuditEventDto {
    fn from(e: &AuditEvent) -> Self {
        AuditEventDto {
            id: e.id.as_uuid(),
            at: e.at,
            actor: e.actor.clone(),
            kind: (&e.kind).into(),
        }
    }
}

impl TryFrom<AuditEventDto> for AuditEvent {
    type Error = AccountingError;

    fn try_from(dto: AuditEventDto) -> Result<Self, Self::Error> {
        Ok(AuditEvent {
            id: AuditEventId::from(dto.id),
            at: dto.at,
            actor: dto.actor,
            kind: dto.kind.try_into()?,
        })
    }
}

#[cfg(test)]
#[path = "audit_tests.rs"]
mod tests;
