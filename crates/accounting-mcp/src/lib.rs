//! MCP server exposing the accounting operations as tools.

mod error;
mod helpers;
mod requests;
mod responses;
mod server;
mod tools;

pub use error::{to_mcp_error, McpToolError};
pub use requests::*;
pub use server::McpServer;

use accounting_service::AccountingContext;
use rmcp::{
    handler::server::router::tool::ToolRouter,
    model::{Implementation, ProtocolVersion, ServerCapabilities, ServerInfo},
    tool_handler, ServerHandler,
};
use std::sync::Arc;

/// The MCP tool server over one accounting context.
#[derive(Clone)]
pub struct AccountingMcpServer {
    pub(crate) ctx: Arc<AccountingContext>,
    tool_router: ToolRouter<Self>,
}

impl AccountingMcpServer {
    /// Builds the server with every tool registered.
    pub fn new(ctx: Arc<AccountingContext>) -> Self {
        Self {
            ctx,
            tool_router: Self::account_router()
                + Self::settings_router()
                + Self::fiscal_year_router()
                + Self::draft_router()
                + Self::voucher_router()
                + Self::report_router()
                + Self::moms_router()
                + Self::files_router(),
        }
    }

    /// Sorted names of every registered tool.
    pub fn tool_names(&self) -> Vec<String> {
        let mut names: Vec<String> = self
            .tool_router
            .list_all()
            .into_iter()
            .map(|t| t.name.to_string())
            .collect();
        names.sort();
        names
    }
}

#[tool_handler]
impl ServerHandler for AccountingMcpServer {
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            protocol_version: ProtocolVersion::V_2024_11_05,
            capabilities: ServerCapabilities::builder().enable_tools().build(),
            server_info: Implementation::from_build_env(),
            instructions: Some(
                "Swedish double-entry bookkeeping (BAS 2026, SIE 4). Posted vouchers are \
                 immutable; correct with storno_voucher. Amounts are decimal strings in SEK. \
                 File tools take absolute paths on the server's machine."
                    .into(),
            ),
        }
    }
}
