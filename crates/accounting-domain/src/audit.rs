use crate::account_number::AccountNumber;
use crate::clock::Clock;
use crate::id_gen::IdGen;
use crate::ids::{uuid_newtype, FiscalYearId, VoucherId};
use crate::voucher::VoucherNumber;
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;

uuid_newtype!(
    /// Identity of one audit event.
    AuditEventId
);

/// One entry of the behandlingshistorik: who did what, and when.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditEvent {
    pub id: AuditEventId,
    pub at: DateTime<Utc>,
    pub actor: String,
    pub kind: AuditKind,
}

/// What happened; serialized as an internally tagged object with snake_case `type`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AuditKind {
    VoucherPosted {
        id: VoucherId,
        number: VoucherNumber,
    },
    VoucherStornoed {
        original: VoucherId,
        storno: VoucherId,
    },
    /// A posted voucher stored with its original number by SIE import.
    VoucherImported {
        id: VoucherId,
        number: VoucherNumber,
    },
    DraftCreated {
        id: VoucherId,
    },
    DraftUpdated {
        id: VoucherId,
    },
    DraftDeleted {
        id: VoucherId,
    },
    PeriodLocked {
        through: NaiveDate,
    },
    FiscalYearCreated {
        id: FiscalYearId,
    },
    YearClosed {
        id: FiscalYearId,
    },
    AccountCreated {
        number: AccountNumber,
    },
    AccountDeactivated {
        number: AccountNumber,
    },
    /// The BAS seed chart written by `initialize`.
    ChartSeeded {
        count: usize,
    },
    SettingsChanged,
}

impl AuditKind {
    /// The serde tag, e.g. "voucher_posted"; adapters store it in an indexed column.
    pub const fn name(&self) -> &'static str {
        match self {
            Self::VoucherPosted { .. } => "voucher_posted",
            Self::VoucherStornoed { .. } => "voucher_stornoed",
            Self::VoucherImported { .. } => "voucher_imported",
            Self::DraftCreated { .. } => "draft_created",
            Self::DraftUpdated { .. } => "draft_updated",
            Self::DraftDeleted { .. } => "draft_deleted",
            Self::PeriodLocked { .. } => "period_locked",
            Self::FiscalYearCreated { .. } => "fiscal_year_created",
            Self::YearClosed { .. } => "year_closed",
            Self::AccountCreated { .. } => "account_created",
            Self::AccountDeactivated { .. } => "account_deactivated",
            Self::ChartSeeded { .. } => "chart_seeded",
            Self::SettingsChanged => "settings_changed",
        }
    }
}

impl AuditEvent {
    /// Stamps `at` from `clock` and `id` from `ids`; `actor` is supplied by the operations layer.
    pub fn new(ids: &dyn IdGen, clock: &dyn Clock, actor: &str, kind: AuditKind) -> AuditEvent {
        AuditEvent {
            id: AuditEventId::generate(ids),
            at: clock.now(),
            actor: actor.to_string(),
            kind,
        }
    }
}

impl fmt::Display for AuditKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::VoucherPosted { id, number } => write!(f, "voucher {number} posted ({id})"),
            Self::VoucherStornoed { original, storno } => {
                write!(f, "voucher {original} reversed by storno {storno}")
            }
            Self::VoucherImported { id, number } => write!(f, "voucher {number} imported ({id})"),
            Self::DraftCreated { id } => write!(f, "draft {id} created"),
            Self::DraftUpdated { id } => write!(f, "draft {id} updated"),
            Self::DraftDeleted { id } => write!(f, "draft {id} deleted"),
            Self::PeriodLocked { through } => {
                write!(f, "period locked through {}", through.format("%Y-%m-%d"))
            }
            Self::FiscalYearCreated { id } => write!(f, "fiscal year {id} created"),
            Self::YearClosed { id } => write!(f, "fiscal year {id} closed"),
            Self::AccountCreated { number } => write!(f, "account {number} created"),
            Self::AccountDeactivated { number } => write!(f, "account {number} deactivated"),
            Self::ChartSeeded { count } => write!(f, "chart seeded with {count} accounts"),
            Self::SettingsChanged => write!(f, "company settings changed"),
        }
    }
}

impl fmt::Display for AuditEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} {}: {}",
            self.at.format("%Y-%m-%dT%H:%M:%SZ"),
            self.actor,
            self.kind
        )
    }
}

#[cfg(test)]
#[path = "audit_tests.rs"]
mod tests;
