mod accounts;
mod drafts;
mod files;
mod fiscal_years;
mod moms;
mod reports;
mod settings;
mod vouchers;

use crate::AccountingMcpServer;
use accounting_service::AccountingContext;

impl AccountingMcpServer {
    /// A context whose posted_by and audit actor is `posted_by`, defaulting to "mcp".
    pub(crate) fn acting_as(&self, posted_by: Option<&str>) -> AccountingContext {
        self.ctx
            .as_ref()
            .clone()
            .with_actor(posted_by.unwrap_or("mcp"))
    }
}
