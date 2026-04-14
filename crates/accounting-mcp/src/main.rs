#[cfg(not(any(feature = "json", feature = "sqlite")))]
compile_error!("accounting-mcp binary requires at least one backend feature: `json` or `sqlite`.");

use anyhow::Result;

mod server;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive(tracing::Level::INFO.into()),
        )
        .with_writer(std::io::stderr)
        .init();

    let args: Vec<String> = std::env::args().collect();
    let data_file = args.get(1).cloned().unwrap_or_else(|| "accounting.json".into());

    server::McpServer::new(data_file).run().await
}
