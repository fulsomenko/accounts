use accounting_core::{AccountingResult, Decimal};
use accounting_domain::{
    AccountType, BalanceSheet, IncomeStatement, TrialBalance, TrialBalanceLine,
};
use accounting_persistence::StorageProvider;
use chrono::Datelike;
use chrono::{NaiveDate, Utc};

pub struct ReportingService<'a, S: StorageProvider> {
    storage: &'a S,
}

impl<'a, S: StorageProvider> ReportingService<'a, S> {
    pub fn new(storage: &'a S) -> Self {
        Self { storage }
    }

    pub async fn generate_trial_balance(
        &self,
        start: NaiveDate,
        end: NaiveDate,
    ) -> AccountingResult<TrialBalance> {
        let accounts = self.storage.accounts().find_active().await?;
        let balances = self.storage.accounts().get_all_balances().await?;

        let mut lines = Vec::new();
        let mut total_debits = Decimal::ZERO;
        let mut total_credits = Decimal::ZERO;

        for account in &accounts {
            if let Some(balance) = balances
                .iter()
                .find(|b| b.account_number == account.account_number)
            {
                // Fetch period transactions
                let transactions = self
                    .storage
                    .ledger()
                    .find_by_account(account.account_number, Some(start), Some(end))
                    .await?;

                let period_debits: Decimal = transactions.iter().map(|t| t.debit_amount).sum();
                let period_credits: Decimal = transactions.iter().map(|t| t.credit_amount).sum();

                total_debits += period_debits;
                total_credits += period_credits;

                lines.push(TrialBalanceLine {
                    account_number: account.account_number,
                    account_name: account.account_name.clone(),
                    account_type: account.account_type,
                    opening_balance: balance.opening_balance,
                    period_debits,
                    period_credits,
                    closing_balance: balance.opening_balance + period_debits - period_credits,
                });
            }
        }

        Ok(TrialBalance {
            period_start: start,
            period_end: end,
            accounts: lines,
            total_debits,
            total_credits,
            generated_at: Utc::now(),
        })
    }

    pub async fn generate_balance_sheet(&self, as_of: NaiveDate) -> AccountingResult<BalanceSheet> {
        let start = NaiveDate::from_ymd_opt(as_of.year(), 1, 1).unwrap_or(as_of);
        let trial = self.generate_trial_balance(start, as_of).await?;

        let assets: Vec<TrialBalanceLine> = trial
            .accounts
            .iter()
            .filter(|l| l.account_type == AccountType::Assets)
            .cloned()
            .collect();

        let liabilities: Vec<TrialBalanceLine> = trial
            .accounts
            .iter()
            .filter(|l| l.account_type == AccountType::Liabilities)
            .cloned()
            .collect();

        let equity: Vec<TrialBalanceLine> = trial
            .accounts
            .iter()
            .filter(|l| l.account_type == AccountType::Equity)
            .cloned()
            .collect();

        let total_assets: Decimal = assets.iter().map(|l| l.closing_balance).sum();
        let total_liabilities: Decimal = liabilities.iter().map(|l| l.closing_balance).sum();
        let total_equity: Decimal = equity.iter().map(|l| l.closing_balance).sum();

        Ok(BalanceSheet {
            as_of_date: as_of,
            total_assets,
            total_liabilities,
            total_equity,
            assets,
            liabilities,
            equity,
            generated_at: Utc::now(),
        })
    }

    pub async fn generate_income_statement(
        &self,
        start: NaiveDate,
        end: NaiveDate,
    ) -> AccountingResult<IncomeStatement> {
        let trial = self.generate_trial_balance(start, end).await?;

        let revenue_lines: Vec<TrialBalanceLine> = trial
            .accounts
            .iter()
            .filter(|l| l.account_type == AccountType::Revenue)
            .cloned()
            .collect();

        let expense_lines: Vec<TrialBalanceLine> = trial
            .accounts
            .iter()
            .filter(|l| l.account_type == AccountType::Expenses)
            .cloned()
            .collect();

        let total_revenue: Decimal = revenue_lines.iter().map(|l| l.closing_balance).sum();
        let total_expenses: Decimal = expense_lines.iter().map(|l| l.closing_balance).sum();

        Ok(IncomeStatement {
            period_start: start,
            period_end: end,
            total_revenue,
            total_expenses,
            net_income: total_revenue - total_expenses,
            revenue_lines,
            expense_lines,
            generated_at: Utc::now(),
        })
    }
}
