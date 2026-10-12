use anyhow::Result;
use clap::Parser;

use accounting_service::{default_registry, open_context, AccountingContext};

use crate::cmd;
use crate::commands::{Cli, Commands, VatCommands};
use crate::output_reports::print_moms;
use crate::parse::parse_date;
use accounting_domain::reports::DateRange;
use accounting_service::AccountingOperations;

pub struct CliApp;

impl CliApp {
    pub async fn run() -> Result<()> {
        let cli = Cli::parse();
        let ctx = open_context(&cli.data, &default_registry())
            .await?
            .with_actor(&cli.by);
        match cli.command {
            None => Self::run_tui(ctx).await,
            Some(cmd) => dispatch(cmd, &ctx).await,
        }
    }

    #[cfg(feature = "tui")]
    async fn run_tui(ctx: AccountingContext) -> Result<()> {
        accounting_tui::run_with_context(std::sync::Arc::new(ctx)).await
    }

    #[cfg(not(feature = "tui"))]
    async fn run_tui(_ctx: AccountingContext) -> Result<()> {
        anyhow::bail!(
            "TUI not available in this build. Run `accounting --help` for available subcommands."
        )
    }
}

async fn dispatch(cmd: Commands, ctx: &AccountingContext) -> Result<()> {
    match cmd {
        Commands::Init(args) => cmd::init::handle(args, ctx).await,
        Commands::Account { cmd } => cmd::account::handle(cmd, ctx).await,
        Commands::Voucher { cmd } => cmd::voucher::handle(cmd, ctx).await,
        Commands::FiscalYear { cmd } => cmd::fiscal_year::handle(cmd, ctx).await,
        Commands::Bokslut { cmd } => cmd::bokslut::handle(cmd, ctx).await,
        Commands::Report { cmd } => cmd::report::handle(cmd, ctx).await,
        Commands::Vat { cmd } => handle_vat(cmd, ctx).await,
        Commands::Moms { cmd } => cmd::moms::handle(cmd, ctx).await,
        Commands::Sie { cmd } => cmd::sie::handle(cmd, ctx).await,
        Commands::Ink2 { cmd } => cmd::ink2::handle(cmd, ctx).await,
        Commands::K2 { cmd } => cmd::k2::handle(cmd, ctx).await,
    }
}

async fn handle_vat(cmd: VatCommands, ctx: &AccountingContext) -> Result<()> {
    match cmd {
        VatCommands::Report { start, end } => {
            let range = DateRange::new(parse_date(&start)?, parse_date(&end)?)?;
            print_moms(&ctx.momsdeklaration(range).await?);
        }
    }
    Ok(())
}
