use crate::form::{
    balance_preview, vat_code_label, FormFocus, FormLine, FormMode, LineField, VoucherForm,
};
use crate::voucher_view::truncate;
use accounting_domain::reports::Balances;
use accounting_domain::{AccountNumber, Amount};
use kanban_tui::{
    components::panel::PanelConfig,
    theme::colors::{HIGHLIGHT_TEXT, LABEL_TEXT, NORMAL_TEXT, SELECTED_BG},
};
use ratatui::{
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::{List, ListItem},
    Frame,
};
use std::str::FromStr;

pub fn render_voucher_form(
    f: &mut Frame,
    area: Rect,
    form: &VoucherForm,
    balances: Option<&Balances>,
) {
    let title = match (form.mode.clone(), form.draft_id.is_some()) {
        (FormMode::Normal, false) => "New Voucher  -- NORMAL --",
        (FormMode::Insert, false) => "New Voucher  -- INSERT --",
        (FormMode::Normal, true) => "Edit Draft  -- NORMAL --",
        (FormMode::Insert, true) => "Edit Draft  -- INSERT --",
    };
    let panel = PanelConfig::new(title).focused(true);
    let inner = panel.block().inner(area);
    let mut lines = header_lines(form);
    for (i, line) in form.lines.iter().enumerate() {
        lines.push(line_row(form, i, line, balances));
        lines.extend(suggestion_lines(form, i));
    }
    lines.push(Line::raw(""));
    lines.push(totals_line(form));
    let used = lines.len();
    lines.extend((used..inner.height as usize).map(|_| Line::raw("")));
    f.render_widget(
        List::new(lines.into_iter().map(ListItem::new).collect::<Vec<_>>()).block(panel.block()),
        area,
    );
}

fn field_line<'a>(label: &str, value: &str, active: bool) -> Line<'a> {
    let style = if active {
        Style::default().bg(SELECTED_BG)
    } else {
        Style::default()
    };
    Line::from(vec![
        Span::styled(format!("  {:<14}", label), Style::default().fg(LABEL_TEXT)),
        Span::styled(value.to_string(), style.fg(NORMAL_TEXT)),
        if active {
            Span::styled("█", style.fg(Color::White))
        } else {
            Span::raw("")
        },
    ])
}

fn header_lines<'a>(form: &VoucherForm) -> Vec<Line<'a>> {
    vec![
        field_line("Date:", &form.date, form.focused == FormFocus::Date),
        field_line(
            "Description:",
            &form.description,
            form.focused == FormFocus::Description,
        ),
        field_line(
            "Underlag:",
            &form.underlag_text,
            form.focused == FormFocus::Underlag,
        ),
        Line::raw(""),
        Line::from(Span::styled(
            format!(
                "  {:<8}  {:<4}  {:<12}  {:<7}  {:<30}  {}",
                "Account", "D/C", "Amount", "VAT", "Name", "Balance"
            ),
            Style::default().fg(LABEL_TEXT),
        )),
    ]
}

fn cell_style(active: bool, fg: Color) -> Style {
    if active {
        Style::default().bg(SELECTED_BG).fg(fg)
    } else {
        Style::default().fg(fg)
    }
}

fn cursor<'a>(active: bool, style: Style) -> Span<'a> {
    if active {
        Span::styled("█", style)
    } else {
        Span::raw("  ")
    }
}

fn line_row<'a>(
    form: &VoucherForm,
    i: usize,
    line: &FormLine,
    balances: Option<&Balances>,
) -> Line<'a> {
    let focused = |field| form.focused == FormFocus::Line(i, field);
    let acct_active = focused(LineField::Account);
    let amt_active = focused(LineField::Amount);
    let acct_style = if acct_active {
        cell_style(true, NORMAL_TEXT)
    } else {
        Style::default().fg(Color::Cyan)
    };
    let amt_style = cell_style(amt_active, amount_color(line));
    let side_style = cell_style(focused(LineField::Side), Color::Yellow);
    let mut row = vec![
        Span::raw("  "),
        Span::styled(format!("{:<8}", line.account), acct_style),
        cursor(acct_active, acct_style),
        Span::styled(format!("[{}]", line.side.label()), side_style),
        Span::raw("  "),
        Span::styled(format!("{:<12}", line.amount), amt_style),
        cursor(amt_active, amt_style),
        vat_span(line, focused(LineField::VatCode)),
        name_span(line),
    ];
    row.extend(balance_spans(line, balances));
    Line::from(row)
}

fn vat_span<'a>(line: &FormLine, active: bool) -> Span<'a> {
    let label = format!("[{}]", vat_code_label(line.vat_code));
    Span::styled(format!("{label:<7}"), cell_style(active, Color::Magenta))
}

fn amount_color(line: &FormLine) -> Color {
    if !line.amount.is_empty() && !line.amount_valid() {
        Color::Red
    } else {
        NORMAL_TEXT
    }
}

fn name_span<'a>(line: &FormLine) -> Span<'a> {
    let resolved = line
        .resolved_name
        .as_deref()
        .unwrap_or(if line.account.is_empty() { "" } else { "?" });
    let unresolved = !line.account.is_empty() && line.resolved_name.is_none();
    let color = if unresolved { Color::Red } else { LABEL_TEXT };
    Span::styled(
        format!("  {:<30}", truncate(resolved, 30)),
        Style::default().fg(color),
    )
}

fn balance_spans<'a>(line: &FormLine, balances: Option<&Balances>) -> Vec<Span<'a>> {
    let Some(balances) = balances else {
        return vec![];
    };
    let Ok(number) = AccountNumber::from_str(&line.account) else {
        return vec![];
    };
    let current = balances.get(number);
    let muted = Style::default().fg(LABEL_TEXT);
    match Amount::from_str(&line.amount) {
        Ok(amt) if amt > Amount::ZERO => {
            let p = balance_preview(number, current, line.side.clone(), amt);
            let color = if p.against_normal {
                Color::Red
            } else {
                HIGHLIGHT_TEXT
            };
            vec![
                Span::styled(p.current.to_string(), muted),
                Span::styled(" → ", muted),
                Span::styled(p.projected.to_string(), Style::default().fg(color)),
            ]
        }
        _ => {
            let p = balance_preview(number, current, line.side.clone(), Amount::ZERO);
            vec![Span::styled(p.current.to_string(), muted)]
        }
    }
}

fn suggestion_lines<'a>(form: &VoucherForm, i: usize) -> Vec<Line<'a>> {
    if form.focused != FormFocus::Line(i, LineField::Account) || !form.has_suggestions() {
        return vec![];
    }
    form.suggestions
        .iter()
        .enumerate()
        .map(|(si, (num, name))| {
            let current = si == form.suggestion_cursor;
            let style = if current {
                Style::default().bg(SELECTED_BG).fg(HIGHLIGHT_TEXT)
            } else {
                Style::default().fg(LABEL_TEXT)
            };
            let prefix = if current { "▸" } else { " " };
            Line::from(Span::styled(
                format!("      {} {:>6}  {}", prefix, num.to_string(), name),
                style,
            ))
        })
        .collect()
}

fn totals_line<'a>(form: &VoucherForm) -> Line<'a> {
    let (dr, cr) = (form.debit_total(), form.credit_total());
    let diff = dr - cr;
    let (text, color) = if form.is_balanced() {
        (
            format!("  Debits: {}  Credits: {}  ✓ Balanced", dr, cr),
            Color::Green,
        )
    } else if diff > Amount::ZERO {
        (
            format!("  Debits: {}  Credits: {}  ↑ +{}", dr, cr, diff),
            Color::Red,
        )
    } else {
        (
            format!("  Debits: {}  Credits: {}  ↓ {}", dr, cr, diff),
            Color::Red,
        )
    };
    Line::from(Span::styled(text, Style::default().fg(color)))
}
