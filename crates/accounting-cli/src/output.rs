use accounting_domain::{
    Account, AccountBalance, BalanceSheet, IncomeStatement, JournalEntry, TrialBalance,
    VatPeriodReport,
};
use rust_decimal::Decimal;

pub fn print_accounts(accounts: &[Account], balances: &[AccountBalance]) {
    println!(
        "{:<8} {:<40} {:<12} {:>15}",
        "Number", "Name", "Type", "Balance"
    );
    println!("{}", "-".repeat(80));
    for account in accounts {
        let balance = balances
            .iter()
            .find(|b| b.account_number == account.account_number)
            .map(|b| b.current_balance)
            .unwrap_or(Decimal::ZERO);
        println!(
            "{:<8} {:<40} {:<12} {:>15.2}",
            account.account_number, account.account_name, account.account_type, balance
        );
    }
}

pub fn print_journal_entries(entries: &[JournalEntry]) {
    println!(
        "{:<12} {:<12} {:<40} {:<10} {:>12}",
        "Voucher", "Date", "Description", "Status", "Amount"
    );
    println!("{}", "-".repeat(90));
    for entry in entries {
        println!(
            "{:<12} {:<12} {:<40} {:<10} {:>12.2}",
            entry.voucher_number,
            entry.entry_date,
            truncate(&entry.description, 40),
            entry.status,
            entry.total_amount
        );
    }
}

pub fn print_trial_balance(report: &TrialBalance) {
    println!(
        "TRIAL BALANCE  {}  –  {}",
        report.period_start, report.period_end
    );
    println!("{}", "=".repeat(90));
    println!(
        "{:<8} {:<35} {:>14} {:>14} {:>14}",
        "Account", "Name", "Debit", "Credit", "Balance"
    );
    println!("{}", "-".repeat(90));
    for line in &report.accounts {
        if line.period_debits != Decimal::ZERO
            || line.period_credits != Decimal::ZERO
            || line.closing_balance != Decimal::ZERO
        {
            println!(
                "{:<8} {:<35} {:>14.2} {:>14.2} {:>14.2}",
                line.account_number,
                truncate(&line.account_name, 35),
                line.period_debits,
                line.period_credits,
                line.closing_balance
            );
        }
    }
    println!("{}", "-".repeat(90));
    println!(
        "{:<44} {:>14.2} {:>14.2}",
        "TOTALS", report.total_debits, report.total_credits
    );
}

pub fn print_balance_sheet(report: &BalanceSheet) {
    println!("BALANCE SHEET  {}", report.as_of_date);
    println!("{}", "=".repeat(60));

    println!("\nASSETS");
    for line in &report.assets {
        println!(
            "  {:<8} {:<35} {:>10.2}",
            line.account_number, line.account_name, line.closing_balance
        );
    }
    println!("  {:>45.2}", report.total_assets);

    println!("\nLIABILITIES");
    for line in &report.liabilities {
        println!(
            "  {:<8} {:<35} {:>10.2}",
            line.account_number, line.account_name, line.closing_balance
        );
    }

    println!("\nEQUITY");
    for line in &report.equity {
        println!(
            "  {:<8} {:<35} {:>10.2}",
            line.account_number, line.account_name, line.closing_balance
        );
    }
    println!("  {:>45.2}", report.total_liabilities + report.total_equity);
}

pub fn print_income_statement(report: &IncomeStatement) {
    println!(
        "INCOME STATEMENT  {}  –  {}",
        report.period_start, report.period_end
    );
    println!("{}", "=".repeat(60));

    println!("\nREVENUE");
    for line in &report.revenue_lines {
        if line.closing_balance != Decimal::ZERO {
            println!(
                "  {:<8} {:<35} {:>10.2}",
                line.account_number, line.account_name, line.closing_balance
            );
        }
    }
    println!("  Total Revenue: {:>10.2}", report.total_revenue);

    println!("\nEXPENSES");
    for line in &report.expense_lines {
        if line.closing_balance != Decimal::ZERO {
            println!(
                "  {:<8} {:<35} {:>10.2}",
                line.account_number, line.account_name, line.closing_balance
            );
        }
    }
    println!("  Total Expenses: {:>10.2}", report.total_expenses);

    println!("\n  Net Income: {:>10.2}", report.net_income);
}

pub fn print_vat_report(report: &VatPeriodReport) {
    println!(
        "VAT REPORT  {}  –  {}",
        report.period_start, report.period_end
    );
    println!("{}", "=".repeat(50));
    println!("Output VAT 25%:  {:>12.2} SEK", report.output_vat_25);
    println!("Output VAT 12%:  {:>12.2} SEK", report.output_vat_12);
    println!("Output VAT 6%:   {:>12.2} SEK", report.output_vat_6);
    println!("Total Output VAT:{:>12.2} SEK", report.total_output_vat());
    println!("Input VAT:       {:>12.2} SEK", report.input_vat);
    println!("{}", "-".repeat(50));
    println!("Net VAT Payable: {:>12.2} SEK", report.net_vat_payable);
    println!();
    println!("EU Sales:        {:>12.2} SEK", report.eu_sales);
    println!("Export Sales:    {:>12.2} SEK", report.export_sales);
}

fn truncate(s: &str, max: usize) -> String {
    if s.len() <= max {
        s.to_string()
    } else {
        format!("{}…", &s[..max - 1])
    }
}
