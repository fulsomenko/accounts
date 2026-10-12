use super::state::ViewMode;
use super::App;
use crate::views::LoadRequest;
use accounting_service::Invalidation;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ReloadPlan {
    pub settings: bool,
    pub accounts: bool,
    pub balances: bool,
    pub drafts: bool,
    pub posted: bool,
    pub fiscal_years: bool,
    pub reports: bool,
    pub huvudbok: bool,
}

/// Maps what a mutation changed to what the views must reload. Both sides
/// are exhaustive so a new `Invalidation` field breaks this build until
/// someone decides what it reloads.
pub(crate) fn reload_plan(inv: Invalidation) -> ReloadPlan {
    let Invalidation {
        accounts,
        settings,
        fiscal_years,
        drafts,
        posted,
        audit: _,
    } = inv;
    ReloadPlan {
        settings,
        accounts,
        balances: accounts || posted,
        drafts,
        posted,
        fiscal_years,
        reports: posted || accounts || fiscal_years || settings,
        huvudbok: posted,
    }
}

impl App {
    /// Reloads exactly what the invalidation names; a report is reloaded only
    /// if it was loaded before.
    pub(crate) async fn apply(&mut self, inv: Invalidation) {
        let plan = reload_plan(inv);
        self.reload_entities(plan).await;
        self.reload_open_view(plan).await;
        self.sync_counts();
    }

    async fn reload_entities(&mut self, plan: ReloadPlan) {
        if plan.settings {
            self.load_settings().await;
        }
        if plan.accounts {
            self.load_accounts().await;
        }
        if plan.drafts {
            self.load_drafts().await;
        }
        if plan.posted {
            self.load_posted().await;
        }
        if plan.balances {
            self.load_balances().await;
        }
    }

    /// Re-runs the open report view's last request when the plan names it.
    async fn reload_open_view(&mut self, plan: ReloadPlan) {
        let request = match &self.mode {
            ViewMode::Reports { state } if plan.reports => state.last.clone(),
            ViewMode::Huvudbok { state } if plan.huvudbok => state.last.clone(),
            ViewMode::FiscalYears { .. } if plan.fiscal_years || plan.settings => {
                Some(LoadRequest::FiscalYears)
            }
            _ => None,
        };
        self.load_request(request).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn none() -> ReloadPlan {
        reload_plan(Invalidation::NONE)
    }

    #[test]
    fn test_reload_plan_drafts_only_reloads_drafts() {
        let plan = reload_plan(Invalidation::drafts());
        assert_eq!(
            plan,
            ReloadPlan {
                drafts: true,
                ..none()
            }
        );
    }

    #[test]
    fn test_reload_plan_draft_posted_reloads_drafts_posted_balances_reports_huvudbok() {
        let plan = reload_plan(Invalidation::draft_posted());
        assert_eq!(
            plan,
            ReloadPlan {
                drafts: true,
                posted: true,
                balances: true,
                reports: true,
                huvudbok: true,
                ..none()
            }
        );
    }

    #[test]
    fn test_reload_plan_accounts_reloads_accounts_balances_reports() {
        let plan = reload_plan(Invalidation::accounts());
        assert_eq!(
            plan,
            ReloadPlan {
                accounts: true,
                balances: true,
                reports: true,
                ..none()
            }
        );
    }

    #[test]
    fn test_reload_plan_fiscal_years_reloads_fiscal_years_view_and_reports() {
        let plan = reload_plan(Invalidation::fiscal_years());
        assert_eq!(
            plan,
            ReloadPlan {
                fiscal_years: true,
                reports: true,
                ..none()
            }
        );
    }

    #[test]
    fn test_reload_plan_none_reloads_nothing() {
        let nothing = ReloadPlan {
            settings: false,
            accounts: false,
            balances: false,
            drafts: false,
            posted: false,
            fiscal_years: false,
            reports: false,
            huvudbok: false,
        };
        assert_eq!(none(), nothing);
    }
}
