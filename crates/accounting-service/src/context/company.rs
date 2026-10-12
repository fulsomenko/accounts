use super::AccountingContext;
use crate::inputs::{InitCompany, SettingsUpdate};
use crate::invalidation::Invalidation;
use accounting_core::{AccountingError, AccountingResult};
use accounting_domain::audit::AuditKind;
use accounting_domain::chart::{bas2026, Account};
use accounting_domain::period::FiscalYear;
use accounting_domain::settings::CompanySettings;
use accounting_domain::FiscalYearId;
use chrono::NaiveDate;

struct InitialState {
    settings: CompanySettings,
    chart: Vec<Account>,
    first_year: Option<FiscalYear>,
}

impl AccountingContext {
    pub(crate) async fn initialize_impl(
        &self,
        input: InitCompany,
    ) -> AccountingResult<Invalidation> {
        if self.backend.get_settings().await?.is_some() {
            return Err(AccountingError::InvalidInput {
                message: "company already initialized".into(),
            });
        }
        let state = self.build_initial_state(&input).await?;
        self.write_initial_state(state).await?;
        Ok(Invalidation::ALL)
    }

    async fn build_initial_state(&self, input: &InitCompany) -> AccountingResult<InitialState> {
        let settings = CompanySettings::new(
            &input.name,
            input.org_number.clone(),
            input.vat_period,
            input.default_series.clone(),
        )?;
        let existing = self.backend.list_fiscal_years().await?;
        let first_year = if existing.is_empty() {
            let id = FiscalYearId::generate(self.ids.as_ref());
            let (start, end) = (input.first_year_start, input.first_year_end);
            Some(FiscalYear::create(id, start, end, &[])?)
        } else {
            None
        };
        let chart = bas2026().map_err(|e| AccountingError::Internal {
            message: e.to_string(),
        })?;
        Ok(InitialState {
            settings,
            chart,
            first_year,
        })
    }

    async fn write_initial_state(&self, state: InitialState) -> AccountingResult<()> {
        let InitialState {
            settings,
            chart,
            first_year,
        } = state;
        let event = self.audit(AuditKind::SettingsChanged);
        self.backend.put_settings(settings, event).await?;
        if self.backend.list_accounts().await?.is_empty() {
            let count = chart.len();
            let event = self.audit(AuditKind::ChartSeeded { count });
            self.backend.seed_chart(chart, event).await?;
        }
        if let Some(year) = first_year {
            let event = self.audit(AuditKind::FiscalYearCreated { id: year.id() });
            self.backend.create_fiscal_year(year, event).await?;
        }
        Ok(())
    }

    pub(crate) async fn update_settings_impl(
        &self,
        update: SettingsUpdate,
    ) -> AccountingResult<(CompanySettings, Invalidation)> {
        let current = self.load_settings().await?;
        let validated = CompanySettings::new(
            update.name.as_deref().unwrap_or(&current.name),
            update
                .org_number
                .unwrap_or_else(|| current.org_number.clone()),
            update.vat_period.unwrap_or(current.vat_period),
            update
                .default_series
                .unwrap_or_else(|| current.default_series.clone()),
        )?;
        let settings = CompanySettings::restore(
            validated.name,
            validated.org_number,
            validated.vat_period,
            validated.default_series,
            current.locked_through(),
        );
        self.store_settings(settings, AuditKind::SettingsChanged)
            .await
    }

    pub(crate) async fn lock_through_impl(
        &self,
        date: NaiveDate,
    ) -> AccountingResult<(CompanySettings, Invalidation)> {
        let mut settings = self.load_settings().await?;
        settings.lock_through(date)?;
        self.store_settings(settings, AuditKind::PeriodLocked { through: date })
            .await
    }

    async fn store_settings(
        &self,
        settings: CompanySettings,
        kind: AuditKind,
    ) -> AccountingResult<(CompanySettings, Invalidation)> {
        self.backend
            .put_settings(settings.clone(), self.audit(kind))
            .await?;
        Ok((settings, Invalidation::settings()))
    }
}
