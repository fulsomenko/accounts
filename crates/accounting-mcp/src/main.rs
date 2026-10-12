#[cfg(not(any(feature = "sqlite", feature = "memory")))]
compile_error!("accounting-mcp requires a backend feature: `sqlite` or `memory`.");

use clap::Parser;

#[derive(Parser)]
#[command(name = "accounting-mcp", version, about = "Accounting MCP server")]
struct Args {
    /// Data locator: a .sqlite/.db path or memory:
    #[arg(env = "ACCOUNTING_DATA", default_value = "accounting.sqlite")]
    locator: String,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    accounting_mcp::McpServer::new(Args::parse().locator)
        .run()
        .await
}
