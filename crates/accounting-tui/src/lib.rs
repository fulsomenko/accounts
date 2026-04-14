use std::io;
use std::path::Path;

use accounting_service::{open_store, AccountingService};
use anyhow::Result;
use crossterm::{
    event::{DisableMouseCapture, EnableMouseCapture, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use kanban_tui::{
    components::{generic_list::ListComponent, panel::PanelConfig},
    events::{should_quit, Event, EventHandler},
    scroll_indicators::render_scroll_indicators,
    theme::colors::{HIGHLIGHT_TEXT, LABEL_TEXT, NORMAL_TEXT, SELECTED_BG},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{List, ListItem, Paragraph},
    Terminal,
};

/// Launch the TUI dashboard for the given data file.
pub async fn run(data_path: &Path) -> Result<()> {
    let storage = open_store(data_path).await?;
    let svc = AccountingService::new(storage);
    run_with_service(svc).await
}

pub async fn run_with_service<S: accounting_persistence::StorageProvider>(
    svc: AccountingService<S>,
) -> Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let accounts = svc.list_active_accounts().await?;
    let balances = svc.list_account_balances().await?;

    let mut list = ListComponent::new(false);
    list.update_item_count(accounts.len());

    let mut events = EventHandler::new();

    loop {
        terminal.draw(|f| {
            let size = f.area();
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Min(3), Constraint::Length(3)])
                .split(size);

            let panel = PanelConfig::new("Chart of Accounts").focused(true);
            let inner = panel.block().inner(chunks[0]);
            let raw_viewport = inner.height as usize;
            let adjusted_viewport = list.get_adjusted_viewport_height(raw_viewport);
            let info = list.get_render_info(adjusted_viewport);

            let mut lines: Vec<Line> = Vec::new();

            lines.extend(render_scroll_indicators(
                info.show_above_indicator,
                info.items_above,
                false,
                0,
                "account",
            ));

            for idx in &info.visible_indices {
                let account = &accounts[*idx];
                let balance = balances
                    .iter()
                    .find(|b| b.account_number == account.account_number)
                    .map(|b| b.current_balance)
                    .unwrap_or_default();

                let is_selected = list.get_selected_index() == Some(*idx);
                let bg = if is_selected {
                    Style::default().bg(SELECTED_BG)
                } else {
                    Style::default()
                };

                lines.push(Line::from(vec![
                    Span::styled(
                        format!("{:>5} ", account.account_number),
                        bg.fg(Color::Cyan),
                    ),
                    Span::styled(
                        format!("{:<40}", account.account_name),
                        bg.fg(NORMAL_TEXT),
                    ),
                    Span::styled(
                        format!("{:>12.2} SEK", balance),
                        bg.fg(HIGHLIGHT_TEXT),
                    ),
                ]));
            }

            lines.extend(render_scroll_indicators(
                false,
                0,
                info.show_below_indicator,
                info.items_below,
                "account",
            ));

            let list_widget = List::new(
                lines.into_iter().map(ListItem::new).collect::<Vec<_>>(),
            )
            .block(panel.block());

            f.render_widget(list_widget, chunks[0]);

            let footer = Paragraph::new("j/k: scroll  q: quit")
                .style(Style::default().fg(LABEL_TEXT));
            f.render_widget(footer, chunks[1]);
        })?;

        match events.next().await {
            Some(Event::Key(key)) => {
                if should_quit(&key) || key.code == KeyCode::Esc {
                    events.stop();
                    break;
                }
                match key.code {
                    KeyCode::Char('j') | KeyCode::Down => {
                        list.navigate_down();
                        let raw_h = terminal.size()?.height.saturating_sub(5) as usize;
                        let adj = list.get_adjusted_viewport_height(raw_h);
                        list.ensure_selected_visible(adj);
                    }
                    KeyCode::Char('k') | KeyCode::Up => {
                        list.navigate_up();
                        let raw_h = terminal.size()?.height.saturating_sub(5) as usize;
                        let adj = list.get_adjusted_viewport_height(raw_h);
                        list.ensure_selected_visible(adj);
                    }
                    _ => {}
                }
            }
            Some(Event::Tick) => {}
            None => break,
        }
    }

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen, DisableMouseCapture)?;
    terminal.show_cursor()?;

    Ok(())
}
