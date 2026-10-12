use clap::Parser;
use std::io;
use std::process::ExitCode;

use accounting_service::{default_registry, open_context, AccountingContext};

use crate::cmd;
use crate::commands::{Cli, Commands};
use crate::error::{CliError, CliResult, EXIT_OK};
use crate::render::{emit_error, OutputFormat};

pub struct CliApp;

impl CliApp {
    pub async fn run() -> ExitCode {
        let cli = Cli::parse();
        let fmt = OutputFormat::from_flag(cli.json);
        match Self::execute(cli, fmt).await {
            Ok(()) => ExitCode::from(EXIT_OK),
            Err(err) => {
                emit_error(fmt, &err, &mut io::stderr().lock());
                ExitCode::from(err.exit_code())
            }
        }
    }

    async fn execute(cli: Cli, fmt: OutputFormat) -> CliResult<()> {
        let ctx = open_context(&cli.data, &default_registry())
            .await?
            .with_actor(&cli.by);
        match cli.command {
            None => Self::run_tui(ctx).await,
            Some(cmd) => dispatch(cmd, &ctx, fmt).await,
        }
    }

    #[cfg(feature = "tui")]
    async fn run_tui(ctx: AccountingContext) -> CliResult<()> {
        accounting_tui::run_with_context(std::sync::Arc::new(ctx))
            .await
            .map_err(|e| CliError::Tui(format!("{e:#}")))
    }

    #[cfg(not(feature = "tui"))]
    async fn run_tui(_ctx: AccountingContext) -> CliResult<()> {
        Err(CliError::Unavailable(
            "TUI not available in this build. Run `accounting --help` for available subcommands.",
        ))
    }
}

async fn dispatch(cmd: Commands, ctx: &AccountingContext, fmt: OutputFormat) -> CliResult<()> {
    match cmd {
        Commands::Init(args) => cmd::init::handle(args, ctx, fmt).await,
        Commands::Account { cmd } => cmd::account::handle(cmd, ctx, fmt).await,
        Commands::Voucher { cmd } => cmd::voucher::handle(cmd, ctx, fmt).await,
        Commands::FiscalYear { cmd } => cmd::fiscal_year::handle(cmd, ctx, fmt).await,
        Commands::Bokslut { cmd } => cmd::bokslut::handle(cmd, ctx, fmt).await,
        Commands::Report { cmd } => cmd::report::handle(cmd, ctx, fmt).await,
        Commands::Vat { cmd } => cmd::vat::handle(cmd, ctx, fmt).await,
        Commands::Moms { cmd } => cmd::moms::handle(cmd, ctx, fmt).await,
        Commands::Sie { cmd } => cmd::sie::handle(cmd, ctx, fmt).await,
        Commands::Ink2 { cmd } => cmd::ink2::handle(cmd, ctx, fmt).await,
        Commands::K2 { cmd } => cmd::k2::handle(cmd, ctx, fmt).await,
        Commands::Settings { cmd } => cmd::settings::handle(cmd, ctx, fmt).await,
        Commands::Audit { cmd } => cmd::audit::handle(cmd, ctx, fmt).await,
    }
}
