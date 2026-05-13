use clap::{Parser, Subcommand};
use std::path::PathBuf;

/// Swedish double-entry accounting system
#[derive(Parser, Debug)]
#[command(name = "accounting", version, about, long_about = None)]
pub struct Cli {
    /// Path to the accounting data file (JSON or SQLite)
    #[arg(short, long, default_value = "accounting.json")]
    pub data: PathBuf,

    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Manage the chart of accounts
    Account {
        #[command(subcommand)]
        cmd: AccountCommands,
    },

    /// Manage journal entries
    Journal {
        #[command(subcommand)]
        cmd: JournalCommands,
    },

    /// Generate financial reports
    Report {
        #[command(subcommand)]
        cmd: ReportCommands,
    },

    /// VAT reporting
    Vat {
        #[command(subcommand)]
        cmd: VatCommands,
    },

    /// Export to SIE format
    Sie {
        #[command(subcommand)]
        cmd: SieCommands,
    },
}

#[derive(Subcommand, Debug)]
pub enum AccountCommands {
    /// List all accounts
    List {
        /// Show inactive accounts too
        #[arg(long)]
        all: bool,
    },
    /// Show an account and its balance
    Show {
        /// Account number
        number: u32,
    },
    /// Create a new account
    Create {
        /// Account number (BAS range 1000–9999)
        number: u32,
        /// Account name
        name: String,
        /// Account type (assets, liabilities, equity, revenue, expenses)
        #[arg(short = 't', long)]
        account_type: String,
    },
}

#[derive(Subcommand, Debug)]
pub enum JournalCommands {
    /// List journal entries
    List {
        /// Filter by status (draft, pending, posted, reversed)
        #[arg(long)]
        status: Option<String>,
    },
    /// Show a journal entry
    Show {
        /// Journal entry ID (UUID)
        id: String,
    },
    /// Post a draft journal entry
    Post {
        /// Journal entry ID (UUID)
        id: String,
    },
    /// Create and post a journal entry
    Create {
        /// Entry date (YYYY-MM-DD)
        #[arg(long)]
        date: String,
        /// Description / narration
        #[arg(long)]
        description: String,
        /// Who is posting (defaults to "cli")
        #[arg(long, default_value = "cli")]
        by: String,
        /// Optional reference
        #[arg(long)]
        reference: Option<String>,
        /// Debit or credit line: ACCOUNT:SIDE:AMOUNT  e.g. 1930:d:10000
        /// SIDE: d/debit or c/credit
        #[arg(long = "line", required = true)]
        lines: Vec<String>,
        /// Save as draft only, do not post
        #[arg(long)]
        draft: bool,
    },
}

#[derive(Subcommand, Debug)]
pub enum ReportCommands {
    /// Generate a trial balance
    TrialBalance {
        /// Period start date (YYYY-MM-DD)
        #[arg(long)]
        start: String,
        /// Period end date (YYYY-MM-DD)
        #[arg(long)]
        end: String,
    },
    /// Generate a balance sheet
    BalanceSheet {
        /// As-of date (YYYY-MM-DD)
        #[arg(long)]
        date: String,
    },
    /// Generate an income statement
    IncomeStatement {
        /// Period start date (YYYY-MM-DD)
        #[arg(long)]
        start: String,
        /// Period end date (YYYY-MM-DD)
        #[arg(long)]
        end: String,
    },
}

#[derive(Subcommand, Debug)]
pub enum VatCommands {
    /// Generate a VAT period report
    Report {
        /// Period start date (YYYY-MM-DD)
        #[arg(long)]
        start: String,
        /// Period end date (YYYY-MM-DD)
        #[arg(long)]
        end: String,
    },
}

#[derive(Subcommand, Debug)]
pub enum SieCommands {
    /// Export accounting data to SIE4 format
    Export {
        /// Company name
        #[arg(long)]
        company: String,
        /// Organisation number (optional)
        #[arg(long)]
        org_number: Option<String>,
        /// Fiscal year (YYYY)
        #[arg(long)]
        year: i32,
        /// Output file path
        #[arg(short, long, default_value = "export.sie")]
        output: PathBuf,
    },
}
