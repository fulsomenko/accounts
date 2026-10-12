use crate::list_panel::{render_list_panel, row_style, ListPanel};
use crate::voucher_view::truncate;
use accounting_domain::moms::Momsdeklaration;
use accounting_domain::reports::{Saldobalans, SaldobalansRow};
use kanban_tui::{
    components::panel::PanelConfig,
    theme::colors::{HIGHLIGHT_TEXT, LABEL_TEXT, NORMAL_TEXT},
};
use kanban_view::ListComponent;
use ratatui::{
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::{List, ListItem},
    Frame,
};

pub fn render_saldobalans(f: &mut Frame, area: Rect, report: &Saldobalans, list: &ListComponent) {
    let title = format!("Saldobalans  {}..{}", report.range.start, report.range.end);
    let header = format!(
        "  {:<6}  {:<35}  {:>12}  {:>12}  {:>12}",
        "Acct", "Name", "Debits", "Credits", "Balance"
    );
    let panel = ListPanel {
        title: &title,
        noun: "line",
        header: vec![Line::from(Span::styled(
            header,
            Style::default().fg(LABEL_TEXT),
        ))],
        trailer: vec![Line::raw(""), totals_line(report)],
    };
    render_list_panel(f, area, list, panel, |idx, selected| {
        report
            .rows
            .get(idx)
            .map(|row| saldo_row(row, selected))
            .into_iter()
            .collect()
    });
}

fn totals_line<'a>(report: &Saldobalans) -> Line<'a> {
    let totals = format!(
        "  {:>6}  {:<35}  {:>12}  {:>12}",
        "", "TOTALS", report.total_debit, report.total_credit
    );
    Line::from(Span::styled(totals, Style::default().fg(HIGHLIGHT_TEXT)))
}

fn saldo_row<'a>(row: &SaldobalansRow, selected: bool) -> Line<'a> {
    let bg = row_style(selected);
    Line::from(vec![
        Span::styled(
            format!("  {:>6}  ", row.account.to_string()),
            bg.fg(Color::Cyan),
        ),
        Span::styled(
            format!("{:<35}  ", truncate(&row.name, 35)),
            bg.fg(NORMAL_TEXT),
        ),
        Span::styled(format!("{:>12}  ", row.debit), bg.fg(NORMAL_TEXT)),
        Span::styled(format!("{:>12}  ", row.credit), bg.fg(NORMAL_TEXT)),
        Span::styled(format!("{:>12}", row.closing), bg.fg(HIGHLIGHT_TEXT)),
    ])
}

pub fn render_moms(f: &mut Frame, area: Rect, report: &Momsdeklaration) {
    let title = format!(
        "Momsdeklaration  {}..{}",
        report.period.start, report.period.end
    );
    let panel = PanelConfig::new(title.as_str()).focused(true);
    let mut rows: Vec<(String, accounting_domain::Amount)> = report
        .boxes
        .iter()
        .map(|(ruta, amount)| (format!("Ruta {}", ruta.code()), *amount))
        .collect();
    rows.push(("Ruta 49".to_string(), report.box_49));
    let lines: Vec<Line> = rows
        .iter()
        .map(|(label, amount)| {
            Line::from(vec![
                Span::styled(format!("  {:<20}", label), Style::default().fg(LABEL_TEXT)),
                Span::styled(
                    format!("{:>14} SEK", amount),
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
