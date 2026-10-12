use accounting_domain::{TrialBalance, VatPeriodReport};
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

pub fn render_trial_balance(
    f: &mut Frame,
    area: Rect,
    report: &TrialBalance,
    list: &ListComponent,
) {
    let title = format!(
        "Trial Balance  {}–{}",
        report.period_start, report.period_end
    );
    let panel = PanelConfig::new(title.as_str()).focused(true);
    let inner = panel.block().inner(area);

    let active_lines: Vec<&accounting_domain::TrialBalanceLine> = report
        .accounts
        .iter()
        .filter(|l| {
            l.period_debits != accounting_core::Decimal::ZERO
                || l.period_credits != accounting_core::Decimal::ZERO
        })
        .collect();

    let adjusted_viewport = list.get_adjusted_viewport_height(inner.height as usize);
    let info = list.get_render_info(adjusted_viewport);

    let mut lines: Vec<Line> = Vec::new();
    lines.push(Line::from(Span::styled(
        format!(
            "  {:<6}  {:<35}  {:>12}  {:>12}  {:>12}",
            "Acct", "Name", "Debits", "Credits", "Balance"
        ),
        Style::default().fg(LABEL_TEXT),
    )));
    lines.extend(render_above_indicator(
        info.show_above_indicator,
        info.items_above,
        "line",
    ));

    for idx in &info.visible_indices {
        if *idx >= active_lines.len() {
            continue;
        }
        let l = active_lines[*idx];
        let is_selected = list.get_selected_index() == Some(*idx);
        let bg = if is_selected {
            Style::default().bg(SELECTED_BG)
        } else {
            Style::default()
        };
        lines.push(Line::from(vec![
            Span::styled(format!("  {:>6}  ", l.account_number), bg.fg(Color::Cyan)),
            Span::styled(
                format!("{:<35}  ", truncate(&l.account_name, 35)),
                bg.fg(NORMAL_TEXT),
            ),
            Span::styled(format!("{:>12.2}  ", l.period_debits), bg.fg(NORMAL_TEXT)),
            Span::styled(format!("{:>12.2}  ", l.period_credits), bg.fg(NORMAL_TEXT)),
            Span::styled(
                format!("{:>12.2}", l.closing_balance),
                bg.fg(HIGHLIGHT_TEXT),
            ),
        ]));
    }

    lines.extend(render_below_indicator(
        info.show_below_indicator,
        info.items_below,
        "line",
    ));
    lines.push(Line::raw(""));
    lines.push(Line::from(vec![Span::styled(
        format!(
            "  {:>6}  {:<35}  {:>12.2}  {:>12.2}",
            "", "TOTALS", report.total_debits, report.total_credits
        ),
        Style::default().fg(HIGHLIGHT_TEXT),
    )]));

    f.render_widget(
        List::new(lines.into_iter().map(ListItem::new).collect::<Vec<_>>()).block(panel.block()),
        area,
    );
}

pub fn render_vat_report(f: &mut Frame, area: Rect, report: &VatPeriodReport) {
    let title = format!("VAT Report  {}–{}", report.period_start, report.period_end);
    let panel = PanelConfig::new(title.as_str()).focused(true);

    let rows = [
        ("Output VAT 25%", report.output_vat_25),
        ("Output VAT 12%", report.output_vat_12),
        ("Output VAT 6%", report.output_vat_6),
        ("Input VAT", report.input_vat),
        ("Net VAT payable", report.net_vat_payable),
        ("EU Sales", report.eu_sales),
        ("Export Sales", report.export_sales),
    ];

    let lines: Vec<Line> = rows
        .iter()
        .map(|(label, amount)| {
            Line::from(vec![
                Span::styled(format!("  {:<20}", label), Style::default().fg(LABEL_TEXT)),
                Span::styled(
                    format!("{:>14.2} SEK", amount),
                    Style::default().fg(HIGHLIGHT_TEXT),
                ),
            ])
        })
        .collect();

    f.render_widget(
        List::new(lines.into_iter().map(ListItem::new).collect::<Vec<_>>()).block(panel.block()),
        area,
    );
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        format!("{}…", s.chars().take(max - 1).collect::<String>())
    }
}
