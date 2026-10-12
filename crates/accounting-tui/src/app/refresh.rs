use super::App;
use accounting_service::Invalidation;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ReloadPlan {
    pub settings: bool,
    pub accounts: bool,
    pub balances: bool,
    pub drafts: bool,
    pub posted: bool,
    pub current_year: bool,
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
        current_year: fiscal_years,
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
        if plan.reports {
            self.reload_loaded_reports().await;
        }
        if plan.huvudbok {
            self.reload_huvudbok().await;
        }
        self.sync_counts();
    }

    async fn reload_entities(&mut self, plan: ReloadPlan) {
        if plan.settings {
            self.load_settings().await;
        }
        if plan.accounts {
            self.load_accounts().await;
        }
        if plan.current_year {
            self.load_current_year().await;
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

    async fn reload_loaded_reports(&mut self) {
        if self.data.saldobalans.is_some() {
            self.load_saldobalans().await;
        }
        if self.data.moms.is_some() {
            self.load_moms().await;
        }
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
    fn test_reload_plan_fiscal_years_reloads_current_year_and_reports() {
        let plan = reload_plan(Invalidation::fiscal_years());
        assert_eq!(
            plan,
            ReloadPlan {
                current_year: true,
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
            current_year: false,
            reports: false,
            huvudbok: false,
        };
        assert_eq!(none(), nothing);
    }
}
