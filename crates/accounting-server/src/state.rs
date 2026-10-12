use accounting_backend::{AccountingBackend, PostingMeta};
use accounting_service::AccountingContext;
use std::sync::Arc;
use uuid::Uuid;

#[derive(Clone)]
pub struct AppState {
    pub ctx: Arc<AccountingContext>,
    pub instance_id: Uuid,
}

impl AppState {
    pub fn new(ctx: AccountingContext) -> Self {
        Self {
            ctx: Arc::new(ctx),
            instance_id: Uuid::new_v4(),
        }
    }

    pub fn backend(&self) -> &dyn AccountingBackend {
        self.ctx.backend()
    }

    /// The context acting as `actor` for one request.
    pub fn ops_as(&self, actor: &str) -> AccountingContext {
        self.ctx.as_ref().clone().with_actor(actor)
    }

    pub fn posting_meta<'a>(&'a self, posted_by: &'a str) -> PostingMeta<'a> {
        PostingMeta {
            posted_by,
            clock: self.ctx.clock(),
            ids: self.ctx.ids(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_app_state_is_send_sync_clone() {
        fn assert_traits<T: Send + Sync + Clone>() {}
        assert_traits::<AppState>();
    }
}
