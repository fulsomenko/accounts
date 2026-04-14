#[cfg(not(any(feature = "json", feature = "sqlite")))]
compile_error!("accounting-tui binary requires at least one backend feature: `json` or `sqlite`.");

use anyhow::Result;
use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "accounting-tui", version, about = "Interactive accounting terminal UI")]
struct Args {
    /// Path to the accounting data file
    #[arg(short, long, default_value = "accounting.json")]
    data: PathBuf,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    accounting_tui::run(&args.data).await
}
