use accounting_domain::moms::Momsdeklaration;
use accounting_domain::period::FiscalYear;
use accounting_domain::reports::{
    BalansRakning, ResultatRakning, RrSection, Saldobalans, StatementLine,
};
use accounting_domain::Amount;
use serde::Serialize;
use std::collections::BTreeMap;

/// One account line on a financial statement.
#[derive(Debug, Serialize)]
pub struct StatementLineResponse {
    pub account_number: u16,
    pub account_name: String,
    pub amount: String,
}

/// One trial-balance row.
#[derive(Debug, Serialize)]
pub struct SaldobalansLine {
    pub account_number: u16,
    pub account_name: String,
    pub opening_balance: String,
    pub period_debits: String,
    pub period_credits: String,
    pub closing_balance: String,
}

/// Trial balance for one fiscal year.
#[derive(Debug, Serialize)]
pub struct SaldobalansResponse {
    pub fiscal_year_start: String,
    pub fiscal_year_end: String,
    pub total_debits: String,
    pub total_credits: String,
    pub lines: Vec<SaldobalansLine>,
}

/// Balance sheet as of a date.
#[derive(Debug, Serialize)]
pub struct BalansrakningResponse {
    pub as_of: String,
    pub total_assets: String,
    pub total_equity_and_liabilities: String,
    pub arets_resultat: String,
    pub assets: Vec<StatementLineResponse>,
    pub equity: Vec<StatementLineResponse>,
    pub liabilities: Vec<StatementLineResponse>,
}

/// Income statement for one fiscal year.
#[derive(Debug, Serialize)]
pub struct ResultatrakningResponse {
    pub fiscal_year_start: String,
    pub fiscal_year_end: String,
    pub total_revenue: String,
    pub total_expenses: String,
    pub arets_resultat: String,
    pub revenue: Vec<StatementLineResponse>,
    pub expenses: Vec<StatementLineResponse>,
}

/// VAT declaration boxes for a period.
#[derive(Debug, Serialize)]
pub struct MomsResponse {
    pub period_start: String,
    pub period_end: String,
    pub boxes: BTreeMap<String, String>,
    pub box_49: String,
}

impl From<&StatementLine> for StatementLineResponse {
    fn from(l: &StatementLine) -> Self {
        Self {
            account_number: l.account.get(),
            account_name: l.name.clone(),
            amount: l.amount.to_string(),
        }
    }
}

fn lines(items: &[StatementLine]) -> Vec<StatementLineResponse> {
    items.iter().map(Into::into).collect()
}

impl From<&Saldobalans> for SaldobalansResponse {
    fn from(s: &Saldobalans) -> Self {
        Self {
            fiscal_year_start: s.range.start.to_string(),
            fiscal_year_end: s.range.end.to_string(),
            total_debits: s.total_debit.to_string(),
            total_credits: s.total_credit.to_string(),
            lines: s
                .rows
                .iter()
                .map(|r| SaldobalansLine {
                    account_number: r.account.get(),
                    account_name: r.name.clone(),
                    opening_balance: r.opening.to_string(),
                    period_debits: r.debit.to_string(),
                    period_credits: r.credit.to_string(),
                    closing_balance: r.closing.to_string(),
                })
                .collect(),
        }
    }
}

impl From<&BalansRakning> for BalansrakningResponse {
    fn from(b: &BalansRakning) -> Self {
        Self {
            as_of: b.as_of.to_string(),
            total_assets: b.total_assets.to_string(),
            total_equity_and_liabilities: (b.total_equity + b.total_liabilities).to_string(),
            arets_resultat: b.arets_resultat.to_string(),
            assets: lines(&b.assets),
            equity: lines(&b.equity),
            liabilities: lines(&b.liabilities),
        }
    }
}

impl ResultatrakningResponse {
    /// Costs are shown as positive amounts; every section after operating income counts as cost.
    pub fn new(r: &ResultatRakning, year: &FiscalYear) -> Self {
        let is_revenue = |s: RrSection| s == RrSection::OperatingIncome;
        let revenue: Amount = r
            .blocks
            .iter()
            .filter(|b| is_revenue(b.section))
            .map(|b| b.total)
            .sum();
        let expenses = r
            .blocks
            .iter()
            .filter(|b| !is_revenue(b.section))
            .flat_map(|b| &b.lines)
            .map(|l| StatementLineResponse {
                account_number: l.account.get(),
                account_name: l.name.clone(),
                amount: (-l.amount).to_string(),
            })
            .collect();
        Self {
            fiscal_year_start: year.start().to_string(),
            fiscal_year_end: year.end().to_string(),
            total_revenue: revenue.to_string(),
            total_expenses: (revenue - r.arets_resultat).to_string(),
            arets_resultat: r.arets_resultat.to_string(),
            revenue: r
                .blocks
                .iter()
                .filter(|b| is_revenue(b.section))
                .flat_map(|b| lines(&b.lines))
                .collect(),
            expenses,
        }
    }
}

impl From<&Momsdeklaration> for MomsResponse {
    fn from(m: &Momsdeklaration) -> Self {
        Self {
            period_start: m.period.start.to_string(),
            period_end: m.period.end.to_string(),
            boxes: m
                .boxes
                .iter()
                .filter(|(_, v)| !v.is_zero())
                .map(|(r, v)| (r.to_string(), v.to_string()))
                .collect(),
            box_49: m.box_49.to_string(),
        }
    }
}
