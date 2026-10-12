use anyhow::Result;
use chrono::NaiveDate;
use clap::Parser;

use accounting_core::Decimal;
use accounting_domain::{CreateJournalEntryInput, CreateJournalEntryLineInput};
use accounting_service::{open_store, AccountingService, ReportingService, VatReportingService};

use crate::commands::{
    AccountCommands, Cli, Commands, JournalCommands, ReportCommands, SieCommands, VatCommands,
};
use crate::output;

pub struct CliApp;

impl CliApp {
    pub async fn run() -> Result<()> {
        let cli = Cli::parse();
        let storage = open_store(&cli.data).await?;
        let svc = AccountingService::new(storage);

        match cli.command {
            None => {
                #[cfg(feature = "tui")]
                accounting_tui::run_with_service(svc).await?;
                #[cfg(not(feature = "tui"))]
                anyhow::bail!("TUI not available in this build. Run `accounting --help` for available subcommands.");
            }
            Some(Commands::Account { cmd }) => Self::handle_account(cmd, &svc).await?,
            Some(Commands::Journal { cmd }) => Self::handle_journal(cmd, &svc).await?,
            Some(Commands::Report { cmd }) => Self::handle_report(cmd, &svc).await?,
            Some(Commands::Vat { cmd }) => Self::handle_vat(cmd, &svc).await?,
            Some(Commands::Sie { cmd }) => Self::handle_sie(cmd, &svc).await?,
        }

        Ok(())
    }

    async fn handle_account<S: accounting_persistence::StorageProvider>(
        cmd: AccountCommands,
        svc: &AccountingService<S>,
    ) -> Result<()> {
        match cmd {
            AccountCommands::List { all } => {
                let accounts = if all {
                    svc.list_accounts().await?
                } else {
                    svc.list_active_accounts().await?
                };
                let balances = svc.list_account_balances().await?;
                output::print_accounts(&accounts, &balances);
            }
            AccountCommands::Show { number } => {
                let account = svc.get_account(number).await?;
                let balance = svc.get_account_balance(number).await?;
                println!(
                    "{}: {} ({})",
                    account.account_number, account.account_name, account.account_type
                );
                if let Some(b) = balance {
                    println!("Balance: {:.2} SEK", b.current_balance);
                    println!(
                        "YTD Debits: {:.2} | YTD Credits: {:.2}",
                        b.ytd_debit_total, b.ytd_credit_total
                    );
                }
            }
            AccountCommands::Create {
                number,
                name,
                account_type,
            } => {
                let at = parse_account_type(&account_type)?;
                let account = svc.create_account(number, name, at).await?;
                println!(
                    "Created: {} - {}",
                    account.account_number, account.account_name
                );
            }
        }
        Ok(())
    }

    async fn handle_journal<S: accounting_persistence::StorageProvider>(
        cmd: JournalCommands,
        svc: &AccountingService<S>,
    ) -> Result<()> {
        match cmd {
            JournalCommands::List { status: _ } => {
                let entries = svc.list_journal_entries().await?;
                output::print_journal_entries(&entries);
            }
            JournalCommands::Show { id } => {
                let uuid = id.parse()?;
                let entry = svc.get_journal_entry(uuid).await?;
                println!(
                    "Voucher: {} | Date: {} | Status: {}",
                    entry.voucher_number, entry.entry_date, entry.status
                );
                println!("Description: {}", entry.description);
                println!(
                    "{:<8} {:<30} {:>12} {:>12}",
                    "Account", "Description", "Debit", "Credit"
                );
                for line in &entry.lines {
                    println!(
                        "{:<8} {:<30} {:>12.2} {:>12.2}",
                        line.account_number,
                        line.description,
                        line.debit_amount,
                        line.credit_amount
                    );
                }
                println!("Total: {:.2}", entry.total_amount);
            }
            JournalCommands::Post { id } => {
                let uuid = id.parse()?;
                let entry = svc.post_journal_entry(uuid, "cli").await?;
                println!("Posted: {} ({})", entry.voucher_number, entry.journal_id);
            }
            JournalCommands::Create {
                date,
                description,
                by,
                reference,
                lines,
                draft,
            } => {
                let entry_date = parse_date(&date)?;
                let mut entry_lines = Vec::new();
                for raw in &lines {
                    let parts: Vec<&str> = raw.splitn(3, ':').collect();
                    anyhow::ensure!(
                        parts.len() == 3,
                        "Invalid --line '{}': expected ACCOUNT:SIDE:AMOUNT",
                        raw
                    );
                    let account_number: u32 = parts[0]
                        .parse()
                        .map_err(|_| anyhow::anyhow!("Invalid account number '{}'", parts[0]))?;
                    let amount: Decimal = parts[2]
                        .parse()
                        .map_err(|_| anyhow::anyhow!("Invalid amount '{}'", parts[2]))?;
                    let account = svc
                        .get_account(account_number)
                        .await
                        .map_err(|_| anyhow::anyhow!("Account {} not found", account_number))?;
                    let (debit, credit) = match parts[1].to_lowercase().as_str() {
                        "d" | "dr" | "debit" => (Some(amount), None),
                        "c" | "cr" | "credit" => (None, Some(amount)),
                        other => anyhow::bail!("Unknown side '{}': use d/debit or c/credit", other),
                    };
                    entry_lines.push(CreateJournalEntryLineInput {
                        account_number,
                        account_name: account.account_name,
                        debit_amount: debit,
                        credit_amount: credit,
                        description: description.clone(),
                        cost_center: None,
                        project_code: None,
                        vat_code: None,
                        vat_amount: None,
                        currency: Some("SEK".into()),
                        exchange_rate: None,
                    });
                }
                let input = CreateJournalEntryInput {
                    entry_date,
                    description: description.clone(),
                    reference,
                    created_by: by.clone(),
                    lines: entry_lines,
                };
                let entry = svc.create_journal_entry(input).await?;
                if draft {
                    println!("Draft: {} ({})", entry.voucher_number, entry.journal_id);
                } else {
                    let posted = svc.post_journal_entry(entry.journal_id, &by).await?;
                    println!(
                        "Posted: {} | {} | {}",
                        posted.voucher_number, posted.entry_date, posted.description
                    );
                    println!(
                        "{:<8} {:<30} {:>12} {:>12}",
                        "Account", "Description", "Debit", "Credit"
                    );
                    for line in &posted.lines {
                        println!(
                            "{:<8} {:<30} {:>12.2} {:>12.2}",
                            line.account_number,
                            line.description,
                            line.debit_amount,
                            line.credit_amount
                        );
                    }
                }
            }
        }
        Ok(())
    }

    async fn handle_report<S: accounting_persistence::StorageProvider>(
        cmd: ReportCommands,
        svc: &AccountingService<S>,
    ) -> Result<()> {
        let reporting = ReportingService::new(svc.storage());
        match cmd {
            ReportCommands::TrialBalance { start, end } => {
                let s = parse_date(&start)?;
                let e = parse_date(&end)?;
                let report = reporting.generate_trial_balance(s, e).await?;
                output::print_trial_balance(&report);
            }
            ReportCommands::BalanceSheet { date } => {
                let d = parse_date(&date)?;
                let report = reporting.generate_balance_sheet(d).await?;
                output::print_balance_sheet(&report);
            }
            ReportCommands::IncomeStatement { start, end } => {
                let s = parse_date(&start)?;
                let e = parse_date(&end)?;
                let report = reporting.generate_income_statement(s, e).await?;
                output::print_income_statement(&report);
            }
        }
        Ok(())
    }

    async fn handle_vat<S: accounting_persistence::StorageProvider>(
        cmd: VatCommands,
        svc: &AccountingService<S>,
    ) -> Result<()> {
        let vat_svc = VatReportingService::new(svc.storage());
        match cmd {
            VatCommands::Report { start, end } => {
                let s = parse_date(&start)?;
                let e = parse_date(&end)?;
                let report = vat_svc.generate_period_report(s, e).await?;
                output::print_vat_report(&report);
            }
        }
        Ok(())
    }

    async fn handle_sie<S: accounting_persistence::StorageProvider>(
        cmd: SieCommands,
        svc: &AccountingService<S>,
    ) -> Result<()> {
        use accounting_domain::SieExportService;
        use std::io::Write;

        match cmd {
            SieCommands::Export {
                company,
                org_number,
                year,
                output,
            } => {
                let accounts = svc.list_accounts().await?;
                let balances = svc.list_account_balances().await?;
                let fiscal_start = NaiveDate::from_ymd_opt(year, 1, 1).unwrap();
                let fiscal_end = NaiveDate::from_ymd_opt(year, 12, 31).unwrap();
                let entries = svc
                    .list_journal_entries_by_date(fiscal_start, fiscal_end)
                    .await?;

                let sie_doc = SieExportService::generate_sie4(
                    company,
                    org_number,
                    fiscal_start,
                    fiscal_end,
                    &accounts,
                    &balances,
                    &entries,
                    env!("CARGO_PKG_VERSION"),
                )?;

                let content = SieExportService::serialize_sie4(&sie_doc);
                let mut file = std::fs::File::create(&output)?;
                file.write_all(content.as_bytes())?;
                println!(
                    "Exported {} vouchers to {}",
                    sie_doc.vouchers.len(),
                    output.display()
                );
            }
        }
        Ok(())
    }
}

fn parse_date(s: &str) -> Result<NaiveDate> {
    NaiveDate::parse_from_str(s, "%Y-%m-%d")
        .map_err(|e| anyhow::anyhow!("Invalid date '{}': {}", s, e))
}

fn parse_account_type(s: &str) -> Result<accounting_domain::AccountType> {
    use accounting_domain::AccountType;
    match s.to_lowercase().as_str() {
        "assets" | "asset" => Ok(AccountType::Assets),
        "liabilities" | "liability" => Ok(AccountType::Liabilities),
        "equity" => Ok(AccountType::Equity),
        "revenue" | "income" => Ok(AccountType::Revenue),
        "expenses" | "expense" => Ok(AccountType::Expenses),
        _ => Err(anyhow::anyhow!(
            "Unknown account type '{}'. Use: assets, liabilities, equity, revenue, expenses",
            s
        )),
    }
}
