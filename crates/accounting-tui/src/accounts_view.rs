use crate::list_panel::{render_list_panel, row_style, ListPanel};
use accounting_domain::chart::Account;
use accounting_domain::reports::{presented, Balances};
use accounting_domain::Amount;
use kanban_tui::theme::colors::{HIGHLIGHT_TEXT, NORMAL_TEXT};
use kanban_view::ListComponent;
use ratatui::{
    layout::Rect,
    style::Color,
    text::{Line, Span},
    Frame,
};

pub fn render_accounts(
    f: &mut Frame,
    area: Rect,
    accounts: &[Account],
    balances: Option<&Balances>,
    list: &ListComponent,
) {
    let panel = ListPanel {
        title: "Chart of Accounts",
        noun: "account",
        header: vec![],
        trailer: vec![],
    };
    render_list_panel(f, area, list, panel, |idx, selected| {
        accounts
            .get(idx)
            .map(|account| account_line(account, balances, selected))
            .into_iter()
            .collect()
    });
}

fn account_line<'a>(account: &Account, balances: Option<&Balances>, selected: bool) -> Line<'a> {
    let balance = presented(
        account.number,
        balances.map_or(Amount::ZERO, |b| b.get(account.number)),
    );
    let bg = row_style(selected);
    Line::from(vec![
        Span::styled(
            format!("{:>5} ", account.number.to_string()),
            bg.fg(Color::Cyan),
        ),
        Span::styled(format!("{:<40}", account.name), bg.fg(NORMAL_TEXT)),
        Span::styled(format!("{:>12} SEK", balance), bg.fg(HIGHLIGHT_TEXT)),
    ])
}
