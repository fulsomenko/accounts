use super::{presented, DateRange, LedgerView, StatementLine};
use crate::account_number::AccountClass;
use crate::ids::FiscalYearId;
use crate::money::Amount;
use crate::period::FiscalYear;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum RrSection {
    OperatingIncome,
    OperatingExpenses,
    FinancialItems,
    Appropriations,
    Tax,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RrBlock {
    pub section: RrSection,
    pub lines: Vec<StatementLine>,
    pub total: Amount,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResultatRakning {
    pub year: FiscalYearId,
    pub range: DateRange,
    pub blocks: Vec<RrBlock>,
    pub rorelseresultat: Amount,
    pub resultat_efter_finansiella_poster: Amount,
    pub resultat_fore_skatt: Amount,
    pub arets_resultat: Amount,
}

fn section_of(class: AccountClass) -> Option<RrSection> {
    match class {
        AccountClass::Revenue => Some(RrSection::OperatingIncome),
        AccountClass::Expense => Some(RrSection::OperatingExpenses),
        AccountClass::FinancialItem | AccountClass::FinancialExpense => {
            Some(RrSection::FinancialItems)
        }
        AccountClass::Appropriation => Some(RrSection::Appropriations),
        AccountClass::Tax => Some(RrSection::Tax),
        AccountClass::Result
        | AccountClass::Asset
        | AccountClass::Equity
        | AccountClass::Liability => None,
    }
}

impl<'a> LedgerView<'a> {
    pub fn resultatrakning(&self, year: &FiscalYear) -> ResultatRakning {
        let range = DateRange::of_year(year);
        let blocks = self.rr_blocks(range);
        let up_to = |last: RrSection| -> Amount {
            blocks
                .iter()
                .filter(|b| b.section <= last)
                .map(|b| b.total)
                .sum()
        };
        ResultatRakning {
            year: year.id(),
            range,
            rorelseresultat: up_to(RrSection::OperatingExpenses),
            resultat_efter_finansiella_poster: up_to(RrSection::FinancialItems),
            resultat_fore_skatt: up_to(RrSection::Appropriations),
            arets_resultat: up_to(RrSection::Tax),
            blocks,
        }
    }

    fn rr_blocks(&self, range: DateRange) -> Vec<RrBlock> {
        let mut by_section: BTreeMap<RrSection, Vec<StatementLine>> = BTreeMap::new();
        for (account, (debit, credit)) in self.movements(range) {
            let Some(section) = section_of(account.class()) else {
                continue;
            };
            let amount = presented(account, debit - credit);
            if !amount.is_zero() {
                by_section.entry(section).or_default().push(StatementLine {
                    account,
                    name: self.account_name(account),
                    amount,
                });
            }
        }
        by_section
            .into_iter()
            .map(|(section, lines)| RrBlock {
                section,
                total: lines.iter().map(|l| l.amount).sum(),
                lines,
            })
            .collect()
    }
}
