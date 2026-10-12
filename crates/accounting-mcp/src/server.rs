use crate::AccountingMcpServer;
use accounting_service::{default_registry, open_context};
use rmcp::{transport::stdio, ServiceExt};
use std::sync::Arc;

/// Opens the data locator and serves the tools over stdio.
pub struct McpServer {
    locator: String,
}

impl McpServer {
    /// A runner for the backend `locator` names.
    pub fn new(locator: impl Into<String>) -> Self {
        Self {
            locator: locator.into(),
        }
    }

    /// Serves until the client disconnects.
    pub async fn run(self) -> anyhow::Result<()> {
        init_tracing();
        let ctx = open_context(&self.locator, &default_registry())
            .await?
            .with_actor("mcp");
        let service = AccountingMcpServer::new(Arc::new(ctx))
            .serve(stdio())
            .await?;
        service.waiting().await?;
        Ok(())
    }
}

/// stderr only: stdout carries the MCP protocol.
fn init_tracing() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive(tracing::Level::INFO.into()),
        )
        .with_writer(std::io::stderr)
        .init();
}
