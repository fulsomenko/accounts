use crate::app::state::{Tab, ViewMode};
use crate::app::App;
use crate::help_popup::render_help_popup;
use crate::keymap::{footer_text, form_footer, mode_hints, report_footer_text, ViewId};
use crate::{accounts_view, views, voucher_form_view, voucher_view};
use kanban_tui::theme::colors::{HIGHLIGHT_TEXT, LABEL_TEXT, NORMAL_TEXT, SELECTED_BG};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{Paragraph, Wrap},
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
    if app.help_open {
        render_help_popup(f, f.area(), &mode_hints(&app.mode));
    }
    render_footer(f, chunks[2], app);
}

fn render_footer(f: &mut Frame, area: Rect, app: &App) {
    if app.status.message().is_some() {
        app.status.render(f, area);
        return;
    }
    let hint = Paragraph::new(footer_hint(&app.mode))
        .style(Style::default().fg(LABEL_TEXT))
        .wrap(Wrap { trim: true });
    f.render_widget(hint, area);
}

fn active_tab(mode: &ViewMode) -> Tab {
    match mode {
        ViewMode::ChartOfAccounts | ViewMode::Huvudbok { .. } => Tab::Accounts,
        ViewMode::Vouchers { .. } | ViewMode::VoucherEdit(_) => Tab::Vouchers,
        ViewMode::Reports { .. } => Tab::Reports,
        ViewMode::FiscalYears { .. } => Tab::FiscalYears,
    }
}

fn footer_hint(mode: &ViewMode) -> String {
    match mode {
        ViewMode::ChartOfAccounts => footer_text(ViewId::Accounts),
        ViewMode::Huvudbok { .. } => footer_text(ViewId::Huvudbok),
        ViewMode::Vouchers { .. } => footer_text(ViewId::Vouchers),
        ViewMode::VoucherEdit(form) => form_footer(&form.mode).to_string(),
        ViewMode::Reports { state } => report_footer_text(state.kind),
        ViewMode::FiscalYears { .. } => footer_text(ViewId::FiscalYears),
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
        ViewMode::Huvudbok { state } => views::render_huvudbok(f, area, state, &app.lists.huvudbok),
        ViewMode::Vouchers { wip } => {
            voucher_view::render_vouchers(f, area, data, wip.as_ref(), &app.lists.vouchers)
        }
        ViewMode::VoucherEdit(form) => {
            voucher_form_view::render_voucher_form(f, area, form, data.balances.as_ref())
        }
        ViewMode::Reports { state } => views::render_reports(f, area, state, &app.lists.report),
        ViewMode::FiscalYears { state } => {
            views::render_fiscal_years(f, area, state, &app.lists.report)
        }
    }
}

fn render_tab_bar(active: &Tab) -> Paragraph<'static> {
    let tabs = [
        ("[1] Konton", Tab::Accounts),
        ("[2] Verifikationer", Tab::Vouchers),
        ("[3] Rapporter", Tab::Reports),
        ("[4] Räkenskapsår", Tab::FiscalYears),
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
