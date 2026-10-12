use super::App;
use crossterm::{
    event::{DisableMouseCapture, EnableMouseCapture},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use kanban_tui::events::{Event, EventHandler};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io::{self, Stdout};

type Term = Terminal<CrosstermBackend<Stdout>>;

fn setup_terminal() -> io::Result<Term> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    Terminal::new(CrosstermBackend::new(stdout))
}

fn restore_terminal(terminal: &mut Term) -> io::Result<()> {
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()
}

pub(crate) async fn run_loop(app: &mut App) -> anyhow::Result<()> {
    let mut terminal = setup_terminal()?;
    let mut events = EventHandler::new();
    terminal.draw(|f| app.render(f))?;
    while !app.should_quit() {
        let redraw = match events.next().await {
            Some(Event::Key(key)) => {
                app.set_viewport_height(terminal.size()?.height);
                app.handle_key(key).await;
                true
            }
            Some(Event::Tick) => app.tick(),
            None => break,
        };
        if redraw {
            terminal.draw(|f| app.render(f))?;
        }
    }
    events.stop();
    restore_terminal(&mut terminal)?;
    Ok(())
}
