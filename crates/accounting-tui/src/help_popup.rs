use crate::keymap::KeyHint;
use kanban_tui::components::{panel::PanelConfig, popup::centered_rect};
use kanban_tui::theme::colors::{HIGHLIGHT_TEXT, NORMAL_TEXT};
use ratatui::{
    layout::Rect,
    style::Style,
    text::{Line, Span},
    widgets::{Clear, List, ListItem},
    Frame,
};

pub(crate) fn render_help_popup(f: &mut Frame, area: Rect, hints: &[KeyHint]) {
    let popup = centered_rect(70, 70, area);
    let panel = PanelConfig::new("Hjälp").focused(true);
    let rows: Vec<ListItem> = hints.iter().map(hint_row).collect();
    f.render_widget(Clear, popup);
    f.render_widget(List::new(rows).block(panel.block()), popup);
}

fn hint_row(hint: &KeyHint) -> ListItem<'static> {
    ListItem::new(Line::from(vec![
        Span::styled(
            format!("  {:<10}", hint.label),
            Style::default().fg(HIGHLIGHT_TEXT),
        ),
        Span::styled(hint.description, Style::default().fg(NORMAL_TEXT)),
    ]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keymap::{hints, ViewId};
    use ratatui::{backend::TestBackend, Terminal};

    fn rows(hints: &[KeyHint]) -> Vec<String> {
        let mut terminal = Terminal::new(TestBackend::new(120, 50)).unwrap();
        terminal
            .draw(|f| render_help_popup(f, f.area(), hints))
            .unwrap();
        let buffer = terminal.backend().buffer();
        (0..50)
            .map(|y| {
                (0..120)
                    .map(|x| buffer[(x, y)].symbol().to_string())
                    .collect()
            })
            .collect()
    }

    #[test]
    fn test_help_popup_lists_every_hint_for_voucher_form() {
        let hints = hints(ViewId::VoucherForm);
        let rows = rows(hints);
        for hint in hints {
            assert!(
                rows.iter()
                    .any(|r| r.contains(hint.label) && r.contains(hint.description)),
                "no row with {} and {}",
                hint.label,
                hint.description
            );
        }
    }

    #[test]
    fn test_help_popup_is_titled_hjalp() {
        assert!(rows(hints(ViewId::Accounts))
            .iter()
            .any(|r| r.contains("Hjälp")));
    }
}
