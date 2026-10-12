use crate::journal_form::FormMode;
use crate::{accounts_view, journal_view, reports_view};
use crate::{ReportTab, Tab, ViewMode};
use accounting_domain::{Account, AccountBalance};
use kanban_tui::theme::colors::{HIGHLIGHT_TEXT, LABEL_TEXT, NORMAL_TEXT, SELECTED_BG};
use kanban_view::ListComponent;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::Paragraph,
    Frame,
};

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_ui(
    f: &mut Frame,
    mode: &ViewMode,
    accounts: &[Account],
    balances: &[AccountBalance],
    accounts_list: &ListComponent,
    ledger_list: &ListComponent,
    journal_list: &ListComponent,
    report_list: &ListComponent,
) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Min(3),
            Constraint::Length(3),
        ])
        .split(f.area());

    let active_tab = match mode {
        ViewMode::ChartOfAccounts | ViewMode::LedgerDetail { .. } => Tab::Accounts,
        ViewMode::JournalList { .. } | ViewMode::JournalCreate(_) => Tab::Journal,
        ViewMode::Reports { .. } => Tab::Reports,
    };
    f.render_widget(render_tab_bar(&active_tab), chunks[0]);

    render_content(
        f,
        chunks[1],
        mode,
        accounts,
        balances,
        accounts_list,
        ledger_list,
        journal_list,
        report_list,
    );

    let footer = match mode {
        ViewMode::ChartOfAccounts => "1/2/3: tabs  j/k: scroll  Enter: ledger  q: quit",
        ViewMode::LedgerDetail { .. } => "j/k: scroll  Esc: back  q: quit",
        ViewMode::JournalList { .. } => "1/2/3: tabs  j/k: scroll  n: new  p: post  q: quit",
        ViewMode::JournalCreate(form) => match form.mode {
            FormMode::Normal => "hjkl/arrows: navigate  i/Enter/Space: insert  +/-: lines  Ctrl-S: save  Esc: cancel",
            FormMode::Insert => "Esc: normal mode  Enter: confirm field  (type to edit)",
        },
        ViewMode::Reports { .. } => "1/2/3: tabs  j/k: scroll  v: toggle VAT/Trial  q: quit",
    };
    f.render_widget(
        Paragraph::new(footer).style(Style::default().fg(LABEL_TEXT)),
        chunks[2],
    );
}

#[allow(clippy::too_many_arguments)]
fn render_content(
    f: &mut Frame,
    area: Rect,
    mode: &ViewMode,
    accounts: &[Account],
    balances: &[AccountBalance],
    accounts_list: &ListComponent,
    ledger_list: &ListComponent,
    journal_list: &ListComponent,
    report_list: &ListComponent,
) {
    match mode {
        ViewMode::ChartOfAccounts => {
            accounts_view::render_accounts(f, area, accounts, balances, accounts_list);
        }
        ViewMode::LedgerDetail {
            account_number,
            account_name,
            transactions,
        } => {
            accounts_view::render_ledger(
                f,
                area,
                *account_number,
                account_name,
                transactions,
                ledger_list,
            );
        }
        ViewMode::JournalList { entries, wip } => {
            journal_view::render_journal_list(f, area, entries, wip.as_ref(), journal_list);
        }
        ViewMode::JournalCreate(form) => {
            journal_view::render_journal_create(f, area, form, balances);
        }
        ViewMode::Reports {
            tab,
            trial_balance,
            vat,
        } => match tab {
            ReportTab::TrialBalance => {
                if let Some(tb) = trial_balance {
                    reports_view::render_trial_balance(f, area, tb, report_list);
                } else {
                    f.render_widget(Paragraph::new("Loading…"), area);
                }
            }
            ReportTab::Vat => {
                if let Some(v) = vat {
                    reports_view::render_vat_report(f, area, v);
                } else {
                    f.render_widget(Paragraph::new("Loading…"), area);
                }
            }
        },
    }
}

fn render_tab_bar(active: &Tab) -> Paragraph<'static> {
    let tabs = [
        ("[1] Accounts", Tab::Accounts),
        ("[2] Journal", Tab::Journal),
        ("[3] Reports", Tab::Reports),
    ];
    let mut spans: Vec<Span> = Vec::new();
    for (label, tab) in &tabs {
        if tab == active {
            spans.push(Span::styled(
                format!(" {} ", label),
                Style::default().bg(SELECTED_BG).fg(HIGHLIGHT_TEXT),
            ));
        } else {
            spans.push(Span::styled(
                format!(" {} ", label),
                Style::default().fg(NORMAL_TEXT),
            ));
        }
        spans.push(Span::raw("  "));
    }
    Paragraph::new(Line::from(spans))
}
