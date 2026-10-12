use crate::codes::SeriesCode;
use crate::org_number::OrgNumber;
use accounting_core::AccountingError;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

/// How often the company files its momsdeklaration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VatPeriod {
    Monthly,
    Quarterly,
    Yearly,
}

/// Company-wide bookkeeping settings, including the period lock.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompanySettings {
    pub name: String,
    pub org_number: OrgNumber,
    /// `None` = not VAT registered (momsbefrielse); moms outputs are disabled.
    pub vat_period: Option<VatPeriod>,
    pub default_series: SeriesCode,
    locked_through: Option<NaiveDate>,
}

/// Reasons settings cannot be created or changed.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SettingsError {
    #[error("company name must not be blank")]
    BlankName,
    #[error("period lock cannot move backwards from {current} to {requested}")]
    LockMovesBackward {
        current: NaiveDate,
        requested: NaiveDate,
    },
}

impl CompanySettings {
    /// Trims the name and starts with no period lock.
    pub fn new(
        name: &str,
        org_number: OrgNumber,
        vat_period: Option<VatPeriod>,
        default_series: SeriesCode,
    ) -> Result<CompanySettings, SettingsError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(SettingsError::BlankName);
        }
        Ok(CompanySettings::restore(
            name.to_string(),
            org_number,
            vat_period,
            default_series,
            None,
        ))
    }

    /// Storage rehydration only.
    pub fn restore(
        name: String,
        org_number: OrgNumber,
        vat_period: Option<VatPeriod>,
        default_series: SeriesCode,
        locked_through: Option<NaiveDate>,
    ) -> CompanySettings {
        CompanySettings {
            name,
            org_number,
            vat_period,
            default_series,
            locked_through,
        }
    }

    pub fn locked_through(&self) -> Option<NaiveDate> {
        self.locked_through
    }

    /// Moves the lock forward or keeps it; never backwards.
    pub fn lock_through(&mut self, date: NaiveDate) -> Result<(), SettingsError> {
        match self.locked_through {
            Some(current) if date < current => Err(SettingsError::LockMovesBackward {
                current,
                requested: date,
            }),
            _ => {
                self.locked_through = Some(date);
                Ok(())
            }
        }
    }

    /// True when `date` is on or before the lock date.
    pub fn is_locked(&self, date: NaiveDate) -> bool {
        self.locked_through.is_some_and(|locked| date <= locked)
    }
}

impl From<SettingsError> for AccountingError {
    fn from(e: SettingsError) -> Self {
        AccountingError::InvalidInput {
            message: e.to_string(),
        }
    }
}

#[cfg(test)]
#[path = "settings_tests.rs"]
mod tests;
