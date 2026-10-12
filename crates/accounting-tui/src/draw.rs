use crate::app::state::{ReportTab, Tab, ViewMode};
use crate::app::App;
use crate::voucher_form::FormMode;
use crate::{accounts_view, reports_view, voucher_form_view, voucher_view};
use kanban_tui::theme::colors::{HIGHLIGHT_TEXT, LABEL_TEXT, NORMAL_TEXT, SELECTED_BG};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::Paragraph,
    Frame,
};

pub(crate) fn draw_ui(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Min(3),
            Constraint::Length(3),
        ])
        .split(f.area());

    f.render_widget(render_tab_bar(&active_tab(&app.mode)), chunks[0]);
    if let Some(settings) = &app.data.settings {
        f.render_widget(
            Paragraph::new(settings.name.as_str())
                .style(Style::default().fg(LABEL_TEXT))
                .alignment(Alignment::Right),
            chunks[0],
        );
    }
    render_content(f, chunks[1], app);
    if app.status.message().is_some() {
        app.status.render(f, chunks[2]);
    } else {
        f.render_widget(
            Paragraph::new(footer_hint(&app.mode)).style(Style::default().fg(LABEL_TEXT)),
            chunks[2],
        );
    }
}

fn active_tab(mode: &ViewMode) -> Tab {
    match mode {
        ViewMode::ChartOfAccounts | ViewMode::Huvudbok { .. } => Tab::Accounts,
        ViewMode::Vouchers { .. } | ViewMode::VoucherEdit(_) => Tab::Vouchers,
        ViewMode::Reports { .. } => Tab::Reports,
    }
}

fn footer_hint(mode: &ViewMode) -> &'static str {
    match mode {
        ViewMode::ChartOfAccounts => "1/2/3: tabs  j/k: scroll  Enter: huvudbok  q: quit",
        ViewMode::Huvudbok { .. } => "j/k: scroll  Esc: back  q: quit",
        ViewMode::Vouchers { .. } => {
            "1/2/3: tabs  j/k: scroll  n: new  Enter: edit draft  P: post draft  q: quit"
        }
        ViewMode::VoucherEdit(form) => match form.mode {
            FormMode::Normal => "hjkl/arrows: navigate  i/Enter/Space: insert  +/-: lines  Ctrl-S: save draft  Esc: back",
            FormMode::Insert => "Esc: normal mode  Enter: confirm field  Ctrl-S: save draft  (type to edit)",
        },
        ViewMode::Reports { .. } => "1/2/3: tabs  j/k: scroll  v: toggle saldobalans/moms  q: quit",
    }
}

fn render_content(f: &mut Frame, area: Rect, app: &App) {
    let data = &app.data;
    match &app.mode {
        ViewMode::ChartOfAccounts => accounts_view::render_accounts(
            f,
            area,
            &data.accounts,
            data.balances.as_ref(),
            &app.lists.accounts,
        ),
        ViewMode::Huvudbok { rows, .. } => {
            accounts_view::render_ledger(f, area, rows, &app.lists.huvudbok)
        }
        ViewMode::Vouchers { wip } => {
            voucher_view::render_vouchers(f, area, data, wip.as_ref(), &app.lists.vouchers)
        }
        ViewMode::VoucherEdit(form) => {
            voucher_form_view::render_voucher_form(f, area, form, data.balances.as_ref())
        }
        ViewMode::Reports { tab } => render_report(f, area, app, *tab),
    }
}

fn render_report(f: &mut Frame, area: Rect, app: &App, tab: ReportTab) {
    match tab {
        ReportTab::Saldobalans => match &app.data.saldobalans {
            Some(report) => reports_view::render_saldobalans(f, area, report, &app.lists.report),
            None => f.render_widget(Paragraph::new("No saldobalans loaded"), area),
        },
        ReportTab::Moms => match &app.data.moms {
            Some(report) => reports_view::render_moms(f, area, report),
            None => f.render_widget(Paragraph::new("No momsdeklaration loaded"), area),
        },
    }
}

fn render_tab_bar(active: &Tab) -> Paragraph<'static> {
    let tabs = [
        ("[1] Accounts", Tab::Accounts),
        ("[2] Vouchers", Tab::Vouchers),
        ("[3] Reports", Tab::Reports),
    ];
    let mut spans: Vec<Span> = Vec::new();
    for (label, tab) in &tabs {
        let style = if tab == active {
            Style::default().bg(SELECTED_BG).fg(HIGHLIGHT_TEXT)
        } else {
            Style::default().fg(NORMAL_TEXT)
        };
        spans.push(Span::styled(format!(" {} ", label), style));
        spans.push(Span::raw("  "));
    }
    Paragraph::new(Line::from(spans))
}
