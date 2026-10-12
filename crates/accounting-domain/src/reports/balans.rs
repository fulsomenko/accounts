use super::{presented, Balances, LedgerView, ReportError, StatementLine};
use crate::account_number::AccountClass;
use crate::ids::FiscalYearId;
use crate::money::Amount;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BalansRakning {
    pub as_of: NaiveDate,
    pub year: FiscalYearId,
    pub assets: Vec<StatementLine>,
    pub total_assets: Amount,
    pub equity: Vec<StatementLine>,
    pub arets_resultat: Amount,
    pub prior_years_unbooked_result: Amount,
    pub total_equity: Amount,
    pub liabilities: Vec<StatementLine>,
    pub total_liabilities: Amount,
}

impl BalansRakning {
    pub fn is_balanced(&self) -> bool {
        self.difference().is_zero()
    }

    pub fn difference(&self) -> Amount {
        self.total_assets - self.total_equity - self.total_liabilities
    }
}

fn sum_amounts(lines: &[StatementLine]) -> Amount {
    lines.iter().map(|l| l.amount).sum()
}

impl<'a> LedgerView<'a> {
    pub fn balansrakning(&self, as_of: NaiveDate) -> Result<BalansRakning, ReportError> {
        let balances = self.account_balances(as_of)?;
        let year = self.year_containing(as_of)?;
        let assets = self.side(&balances, AccountClass::Asset);
        let equity = self.side(&balances, AccountClass::Equity);
        let liabilities = self.side(&balances, AccountClass::Liability);
        let arets_resultat = -balances
            .iter()
            .filter(|(n, _)| n.class().is_result_account())
            .map(|(_, v)| v)
            .sum::<Amount>();
        let prior_years_unbooked_result = self.prior_years_result(year.start());
        Ok(BalansRakning {
            as_of,
            year: year.id(),
            total_assets: sum_amounts(&assets),
            total_equity: sum_amounts(&equity) + arets_resultat + prior_years_unbooked_result,
            total_liabilities: sum_amounts(&liabilities),
            assets,
            equity,
            arets_resultat,
            prior_years_unbooked_result,
            liabilities,
        })
    }

    fn side(&self, balances: &Balances, class: AccountClass) -> Vec<StatementLine> {
        balances
            .iter()
            .filter(|(n, _)| n.class() == class)
            .map(|(account, internal)| StatementLine {
                account,
                name: self.account_name(account),
                amount: presented(account, internal),
            })
            .collect()
    }

    fn prior_years_result(&self, year_start: NaiveDate) -> Amount {
        -self
            .lines(move |date| date < year_start)
            .filter(|(_, l)| l.account.class().is_result_account())
            .map(|(_, l)| l.net())
            .sum::<Amount>()
    }
}
