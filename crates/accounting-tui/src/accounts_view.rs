use crate::list_panel::{render_list_panel, row_style, ListPanel};
use accounting_domain::chart::Account;
use accounting_domain::reports::{presented, Balances, Huvudbok, HuvudbokRow};
use accounting_domain::{AccountNumber, Amount};
use kanban_tui::theme::colors::{HIGHLIGHT_TEXT, LABEL_TEXT, NORMAL_TEXT};
use kanban_view::ListComponent;
use ratatui::{
    layout::Rect,
    style::{Color, Style},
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

pub fn render_ledger(f: &mut Frame, area: Rect, book: &Huvudbok, list: &ListComponent) {
    let title = format!("Huvudbok: {} {}", book.account, book.name);
    let muted = Style::default().fg(LABEL_TEXT);
    let mut trailer = Vec::new();
    if book.rows.is_empty() {
        trailer.push(Line::from(Span::styled("  No transactions", muted)));
    }
    trailer.push(Line::from(Span::styled(
        format!(
            "  Closing balance {:>12} SEK",
            presented(book.account, book.closing)
        ),
        Style::default().fg(HIGHLIGHT_TEXT),
    )));
    let panel = ListPanel {
        title: &title,
        noun: "transaction",
        header: vec![Line::from(Span::styled(
            format!(
                "  Opening balance {:>12} SEK",
                presented(book.account, book.opening)
            ),
            muted,
        ))],
        trailer,
    };
    render_list_panel(f, area, list, panel, |idx, selected| {
        book.rows
            .get(idx)
            .map(|row| ledger_row(book.account, row, selected))
            .into_iter()
            .collect()
    });
}

fn amount_cell(amount: Amount) -> String {
    if amount.is_zero() {
        format!("{:>12}", "")
    } else {
        format!("{:>12}", amount)
    }
}

fn ledger_row<'a>(account: AccountNumber, row: &HuvudbokRow, selected: bool) -> Line<'a> {
    let base = row_style(selected);
    Line::from(vec![
        Span::styled(
            format!("{:<12}", row.date.format("%Y-%m-%d")),
            base.fg(LABEL_TEXT),
        ),
        Span::styled(
            format!("{:<10} ", row.number.to_string()),
            base.fg(Color::Cyan),
        ),
        Span::styled(format!("{:<30} ", row.text), base.fg(NORMAL_TEXT)),
        Span::styled(amount_cell(row.debit), base.fg(NORMAL_TEXT)),
        Span::raw("  "),
        Span::styled(amount_cell(row.credit), base.fg(NORMAL_TEXT)),
        Span::raw("  "),
        Span::styled(
            format!("{:>12} SEK", presented(account, row.balance)),
            base.fg(HIGHLIGHT_TEXT),
        ),
    ])
}
