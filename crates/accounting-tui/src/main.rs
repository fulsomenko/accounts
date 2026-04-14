#[cfg(not(any(feature = "json", feature = "sqlite")))]
compile_error!("accounting-tui binary requires at least one backend feature: `json` or `sqlite`.");

use anyhow::Result;
use std::path::PathBuf;
use std::io;

use accounting_service::{AccountingService, open_store};
use clap::Parser;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph},
    Terminal,
};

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
    let storage = open_store(&args.data).await?;
    let svc = AccountingService::new(storage);

    run_tui(svc).await
}

async fn run_tui<S: accounting_persistence::StorageProvider>(
    svc: AccountingService<S>,
) -> Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let accounts = svc.list_active_accounts().await?;
    let balances = svc.list_account_balances().await?;

    loop {
        terminal.draw(|f| {
            let size = f.area();
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Min(3), Constraint::Length(1)])
                .split(size);

            // Account list
            let items: Vec<ListItem> = accounts
                .iter()
                .map(|a| {
                    let balance = balances
                        .iter()
                        .find(|b| b.account_number == a.account_number)
                        .map(|b| b.current_balance)
                        .unwrap_or_default();
                    ListItem::new(Line::from(vec![
                        Span::styled(
                            format!("{:>5} ", a.account_number),
                            Style::default().fg(Color::Cyan),
                        ),
                        Span::raw(format!("{:<40}", a.account_name)),
                        Span::styled(
                            format!("{:>12.2} SEK", balance),
                            Style::default().fg(Color::Yellow),
                        ),
                    ]))
                })
                .collect();

            let list = List::new(items)
                .block(Block::default().title("Chart of Accounts").borders(Borders::ALL));
            f.render_widget(list, chunks[0]);

            // Status bar
            let status = Paragraph::new("q: quit  j/k: scroll")
                .style(Style::default().fg(Color::DarkGray));
            f.render_widget(status, chunks[1]);
        })?;

        if let Event::Key(key) = event::read()? {
            match key.code {
                KeyCode::Char('q') | KeyCode::Esc => break,
                _ => {}
            }
        }
    }

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen, DisableMouseCapture)?;
    terminal.show_cursor()?;

    Ok(())
}
