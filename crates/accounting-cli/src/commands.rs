use crate::cmd::account::AccountCommands;
use crate::cmd::audit::AuditCommands;
use crate::cmd::bokslut::BokslutCommands;
use crate::cmd::fiscal_year::FiscalYearCommands;
use crate::cmd::report::ReportCommands;
use crate::cmd::settings::SettingsCommands;
use crate::cmd::voucher::VoucherCommands;
use crate::parse::{parse_adjustment, parse_date};
use crate::year_arg::YearArg;
use accounting_domain::settings::VatPeriod;
use accounting_domain::Amount;
use chrono::NaiveDate;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

/// Swedish double-entry accounting system
#[derive(Parser, Debug)]
#[command(name = "accounting", version, about, long_about = None)]
pub struct Cli {
    /// Data locator: a .sqlite/.db path or memory:
    #[arg(
        short,
        long,
        env = "ACCOUNTING_DATA",
        default_value = "accounting.sqlite"
    )]
    pub data: String,

    /// Name recorded as posted_by and audit actor
    #[arg(long, global = true, env = "ACCOUNTING_ACTOR", default_value = "cli")]
    pub by: String,

    /// Print the result as a one-line JSON envelope instead of a table
    #[arg(long, global = true)]
    pub json: bool,

    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Create the company: settings, BAS 2026 chart and first fiscal year
    Init(InitArgs),
    /// Manage the chart of accounts
    Account {
        #[command(subcommand)]
        cmd: AccountCommands,
    },
    /// Drafts and posted vouchers (verifikationer)
    #[command(alias = "journal")]
    Voucher {
        #[command(subcommand)]
        cmd: VoucherCommands,
    },
    /// Manage fiscal years (räkenskapsår)
    FiscalYear {
        #[command(subcommand)]
        cmd: FiscalYearCommands,
    },
    /// Year-end closing (bokslut)
    Bokslut {
        #[command(subcommand)]
        cmd: BokslutCommands,
    },
    /// Reports over posted vouchers
    Report {
        #[command(subcommand)]
        cmd: ReportCommands,
    },
    /// VAT (moms) box report
    Vat {
        #[command(subcommand)]
        cmd: VatCommands,
    },
    /// Momsdeklaration and momsredovisning per VAT period
    Moms {
        #[command(subcommand)]
        cmd: MomsCommands,
    },
    /// SIE export and import
    Sie {
        #[command(subcommand)]
        cmd: SieCommands,
    },
    /// Inkomstdeklaration 2 export
    Ink2 {
        #[command(subcommand)]
        cmd: Ink2Commands,
    },
    /// K2 årsredovisning
    K2 {
        #[command(subcommand)]
        cmd: K2Commands,
    },
    /// Company settings (name, org number, VAT period, default series)
    Settings {
        #[command(subcommand)]
        cmd: SettingsCommands,
    },
    /// Behandlingshistorik (append-only audit events)
    Audit {
        #[command(subcommand)]
        cmd: AuditCommands,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum, Default)]
pub enum StatusFilter {
    #[value(alias = "pending")]
    Draft,
    Posted,
    #[value(alias = "reversed")]
    Stornoed,
    #[default]
    All,
}

#[derive(clap::Args, Debug)]
pub struct InitArgs {
    /// Company name
    #[arg(long)]
    pub company: String,
    /// Organisationsnummer NNNNNN-NNNN
    #[arg(long)]
    pub org_number: String,
    /// First fiscal year start (YYYY-MM-DD)
    #[arg(long, value_parser = parse_date)]
    pub year_start: NaiveDate,
    /// First fiscal year end (YYYY-MM-DD, a month end)
    #[arg(long, value_parser = parse_date)]
    pub year_end: NaiveDate,
    /// VAT period; `none` = momsbefriad
    #[arg(long, value_enum, default_value_t = VatPeriodArg::Quarterly)]
    pub vat_period: VatPeriodArg,
    /// Default voucher series
    #[arg(long, default_value = "A")]
    pub series: String,
}

/// CLI spelling of an optional VAT period.
#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum VatPeriodArg {
    Monthly,
    Quarterly,
    Yearly,
    #[value(name = "none")]
    Momsbefriad,
}

impl VatPeriodArg {
    /// `Momsbefriad` maps to no VAT period.
    pub fn to_setting(self) -> Option<VatPeriod> {
        match self {
            VatPeriodArg::Monthly => Some(VatPeriod::Monthly),
            VatPeriodArg::Quarterly => Some(VatPeriod::Quarterly),
            VatPeriodArg::Yearly => Some(VatPeriod::Yearly),
            VatPeriodArg::Momsbefriad => None,
        }
    }
}

#[derive(Subcommand, Debug)]
pub enum VatCommands {
    /// Generate a VAT period report
    Report {
        /// Period start date (YYYY-MM-DD)
        #[arg(long, value_parser = parse_date)]
        start: NaiveDate,
        /// Period end date (YYYY-MM-DD)
        #[arg(long, value_parser = parse_date)]
        end: NaiveDate,
    },
}

#[derive(Subcommand, Debug)]
pub enum MomsCommands {
    /// Momsdeklaration for one period: every box plus the 26xx reconciliation
    Report {
        /// YYYY-MM (monthly), YYYY-Qn (quarterly) or YYYY (yearly: the fiscal year ending in YYYY)
        #[arg(long)]
        period: String,
    },
    /// Create (do not post) the settlement draft moving 26xx to 2650/1650
    Settle {
        /// Same period syntax as `report`
        #[arg(long)]
        period: String,
    },
}

#[derive(Subcommand, Debug)]
pub enum SieCommands {
    /// Export one fiscal year as SIE 4E (CP437)
    Export {
        /// Fiscal year, named by the calendar year its end date falls in
        #[arg(long)]
        year: i32,
        /// Output file
        #[arg(short, long, default_value = "export.se")]
        output: PathBuf,
    },
    /// Import a SIE 4 file (numbered vouchers keep their numbers)
    Import {
        /// Path to the .se / .si file
        file: PathBuf,
    },
}

/// CLI spelling of a yes/no answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum JaNej {
    Ja,
    Nej,
}

#[derive(Subcommand, Debug)]
pub enum Ink2Commands {
    /// Write INFO.SRU and BLANKETTER.SRU for a closed fiscal year
    Export {
        /// Calendar year of the fiscal year's end date, e.g. 2025
        #[arg(long)]
        year: YearArg,
        /// Output directory, created if missing
        #[arg(short, long)]
        output: PathBuf,
        /// Sender postnummer, five digits
        #[arg(long)]
        postnr: String,
        /// Sender postort
        #[arg(long)]
        postort: String,
        /// Sender address
        #[arg(long)]
        adress: Option<String>,
        /// Uppdragstagare (e.g. redovisningskonsult) har biträtt vid upprättandet av årsredovisningen
        #[arg(long, value_enum, default_value = "nej")]
        uppdragstagare: JaNej,
        /// Årsredovisningen har varit föremål för revision
        #[arg(long, value_enum, default_value = "nej")]
        revision: JaNej,
        /// INK2S input field in whole kronor, e.g. --adjust 7653=1200
        #[arg(long = "adjust", value_parser = parse_adjustment)]
        adjust: Vec<(u16, i64)>,
    },
}

#[derive(Subcommand, Debug)]
pub enum K2Commands {
    /// Render the årsredovisning of a closed fiscal year as Markdown
    Render {
        /// Calendar year of the fiscal year's end date, e.g. 2025
        #[arg(long)]
        year: YearArg,
        #[arg(short, long, default_value = "arsredovisning.md")]
        output: PathBuf,
        /// File with the "Allmänt om verksamheten" text
        #[arg(long)]
        verksamhet: PathBuf,
        /// File with the "Väsentliga händelser under räkenskapsåret" text
        #[arg(long)]
        handelser: PathBuf,
        /// Medelantalet anställda under året
        #[arg(long, default_value_t = 0)]
        anstallda: u32,
        /// Medelantalet anställda föregående år
        #[arg(long)]
        anstallda_foregaende: Option<u32>,
        /// Föreslagen utdelning i kronor
        #[arg(long, default_value = "0")]
        utdelning: Amount,
        /// Board member name, repeat per member
        #[arg(long = "styrelse", required = true)]
        styrelse: Vec<String>,
    },
}
