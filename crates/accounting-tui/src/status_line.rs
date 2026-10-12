use kanban_tui::components::{Banner, BannerVariant};
use ratatui::{layout::Rect, Frame};
use std::time::Duration;

const SUCCESS_TTL: Duration = Duration::from_secs(3);

/// One message shown in the footer: errors stay until the next key press,
/// successes expire after a few seconds.
#[derive(Default)]
pub(crate) struct StatusLine {
    current: Option<Banner>,
}

impl StatusLine {
    pub fn error(&mut self, message: impl Into<String>) {
        self.current = Some(Banner::error(message));
    }

    pub fn success(&mut self, message: impl Into<String>) {
        self.current = Some(Banner::success(message));
    }

    /// Called first in key handling: an error shown on the previous frame is cleared.
    pub fn on_key(&mut self) {
        if self
            .current
            .as_ref()
            .is_some_and(|b| b.variant == BannerVariant::Error)
        {
            self.current = None;
        }
    }

    /// Expires a success message; returns true when a redraw is needed.
    pub fn tick(&mut self) -> bool {
        let expired = self
            .current
            .as_ref()
            .is_some_and(|b| b.variant == BannerVariant::Success && b.is_expired(SUCCESS_TTL));
        if expired {
            self.current = None;
        }
        expired
    }

    pub fn message(&self) -> Option<&str> {
        self.current.as_ref().map(|b| b.message.as_str())
    }

    pub fn render(&self, f: &mut Frame, area: Rect) {
        if let Some(banner) = &self.current {
            banner.render(f, area);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    #[test]
    fn test_error_persists_until_next_key() {
        let mut line = StatusLine::default();
        line.error("boom");
        assert!(!line.tick());
        assert_eq!(line.message(), Some("boom"));
        line.on_key();
        assert_eq!(line.message(), None);
    }

    #[test]
    fn test_success_expires_after_ttl() {
        let mut line = StatusLine::default();
        line.success("done");
        assert!(!line.tick());
        let aged = Instant::now().checked_sub(Duration::from_secs(4));
        if let (Some(created_at), Some(banner)) = (aged, line.current.as_mut()) {
            banner.created_at = created_at;
        }
        assert!(line.tick());
        assert_eq!(line.message(), None);
    }

    #[test]
    fn test_success_survives_a_key_press() {
        let mut line = StatusLine::default();
        line.success("done");
        line.on_key();
        assert_eq!(line.message(), Some("done"));
    }
}
