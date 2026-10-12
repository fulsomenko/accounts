#[cfg(not(any(feature = "sqlite", feature = "memory")))]
compile_error!("accounting-tui requires a backend feature: `sqlite` or `memory`.");

use anyhow::Result;
use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "accounting-tui",
    version,
    about = "Interactive accounting terminal UI"
)]
struct Args {
    /// Data locator: a .sqlite/.db path or memory:
    #[arg(
        short,
        long,
        env = "ACCOUNTING_DATA",
        default_value = "accounting.sqlite"
    )]
    data: String,
    /// Name recorded as posted_by and audit actor
    #[arg(long, env = "ACCOUNTING_ACTOR", default_value = "tui")]
    actor: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    accounting_tui::run(&args.data, &args.actor).await
}
