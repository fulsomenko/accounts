use accounting_domain::{Account, AccountBalance, LedgerTransaction};
use kanban_tui::{
    components::panel::PanelConfig,
    scroll_indicators::{render_above_indicator, render_below_indicator},
    theme::colors::{HIGHLIGHT_TEXT, LABEL_TEXT, NORMAL_TEXT, SELECTED_BG},
};
use kanban_view::ListComponent;
use ratatui::{
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::{List, ListItem},
    Frame,
};

pub fn render_accounts(
    f: &mut Frame,
    area: Rect,
    accounts: &[Account],
    balances: &[AccountBalance],
    list: &ListComponent,
) {
    let panel = PanelConfig::new("Chart of Accounts").focused(true);
    let inner = panel.block().inner(area);
    let adjusted_viewport = list.get_adjusted_viewport_height(inner.height as usize);
    let info = list.get_render_info(adjusted_viewport);

    let mut lines: Vec<Line> = Vec::new();
    lines.extend(render_above_indicator(
        info.show_above_indicator,
        info.items_above,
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
            Span::styled(format!("{:<40}", account.account_name), bg.fg(NORMAL_TEXT)),
            Span::styled(format!("{:>12.2} SEK", balance), bg.fg(HIGHLIGHT_TEXT)),
        ]));
    }

    lines.extend(render_below_indicator(
        info.show_below_indicator,
        info.items_below,
        "account",
    ));
    f.render_widget(
        List::new(lines.into_iter().map(ListItem::new).collect::<Vec<_>>()).block(panel.block()),
        area,
    );
}

pub fn render_ledger(
    f: &mut Frame,
    area: Rect,
    account_number: u32,
    account_name: &str,
    transactions: &[LedgerTransaction],
    list: &ListComponent,
) {
    let title = format!("Ledger: {} {}", account_number, account_name);
    let panel = PanelConfig::new(title.as_str()).focused(true);
    let inner = panel.block().inner(area);
    let adjusted_viewport = list.get_adjusted_viewport_height(inner.height as usize);
    let info = list.get_render_info(adjusted_viewport);

    let mut lines: Vec<Line> = Vec::new();
    lines.extend(render_above_indicator(
        info.show_above_indicator,
        info.items_above,
        "transaction",
    ));

    for idx in &info.visible_indices {
        let tx = &transactions[*idx];
        let is_selected = list.get_selected_index() == Some(*idx);
        let base = if tx.is_reversed {
            Style::default().fg(LABEL_TEXT)
        } else if is_selected {
            Style::default().bg(SELECTED_BG)
        } else {
            Style::default()
        };
        let debit_str = if tx.debit_amount.is_zero() {
            format!("{:>12}", "")
        } else {
            format!("{:>12.2}", tx.debit_amount)
        };
        let credit_str = if tx.credit_amount.is_zero() {
            format!("{:>12}", "")
        } else {
            format!("{:>12.2}", tx.credit_amount)
        };
        lines.push(Line::from(vec![
            Span::styled(
                format!("{:<12}", tx.transaction_date.format("%Y-%m-%d")),
                base.fg(LABEL_TEXT),
            ),
            Span::styled(format!("{:<10} ", tx.voucher_number), base.fg(Color::Cyan)),
            Span::styled(format!("{:<30} ", tx.description), base.fg(NORMAL_TEXT)),
            Span::styled(debit_str, base.fg(NORMAL_TEXT)),
            Span::raw("  "),
            Span::styled(credit_str, base.fg(NORMAL_TEXT)),
            Span::raw("  "),
            Span::styled(
                format!("{:>12.2} SEK", tx.running_balance),
                base.fg(HIGHLIGHT_TEXT),
            ),
        ]));
    }

    lines.extend(render_below_indicator(
        info.show_below_indicator,
        info.items_below,
        "transaction",
    ));
    if transactions.is_empty() {
        lines.push(Line::from(Span::styled(
            "  No transactions",
            Style::default().fg(LABEL_TEXT),
        )));
    }
    f.render_widget(
        List::new(lines.into_iter().map(ListItem::new).collect::<Vec<_>>()).block(panel.block()),
        area,
    );
}
