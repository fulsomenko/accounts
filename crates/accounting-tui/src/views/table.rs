use crate::list_panel::{render_list_panel, row_style, ListPanel};
use crate::voucher_view::truncate;
use accounting_domain::{AccountNumber, Amount};
use kanban_tui::theme::colors::{HIGHLIGHT_TEXT, LABEL_TEXT, NORMAL_TEXT};
use kanban_view::ListComponent;
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    Frame,
};

const LABEL_WIDTH: usize = 44;
const COLUMN_WIDTH: usize = 14;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RowKind {
    Header,
    Account,
    Subtotal,
    Total,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ReportRow {
    pub kind: RowKind,
    pub label: String,
    pub account: Option<AccountNumber>,
    pub columns: Vec<String>,
}

impl ReportRow {
    pub fn header(label: &str) -> Self {
        Self::plain(RowKind::Header, label, Vec::new())
    }

    pub fn subtotal(label: &str, columns: Vec<String>) -> Self {
        Self::plain(RowKind::Subtotal, label, columns)
    }

    pub fn total(label: &str, columns: Vec<String>) -> Self {
        Self::plain(RowKind::Total, label, columns)
    }

    pub fn account(account: AccountNumber, label: &str, columns: Vec<String>) -> Self {
        Self {
            account: Some(account),
            ..Self::plain(RowKind::Account, label, columns)
        }
    }

    fn plain(kind: RowKind, label: &str, columns: Vec<String>) -> Self {
        Self {
            kind,
            label: label.to_string(),
            account: None,
            columns,
        }
    }
}

/// `headers[0]` titles the label column; `headers[1..]` title `ReportRow::columns`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ReportTable {
    pub title: String,
    pub headers: Vec<&'static str>,
    pub rows: Vec<ReportRow>,
    pub footer: Option<String>,
}

pub(crate) fn fmt_amount(amount: Amount) -> String {
    amount.fmt_sek()
}

pub(crate) fn render_table(f: &mut Frame, area: Rect, table: &ReportTable, list: &ListComponent) {
    let panel = ListPanel {
        title: &table.title,
        noun: "row",
        header: vec![header_line(&table.headers)],
        trailer: table.footer.iter().map(|t| footer_line(t)).collect(),
    };
    render_list_panel(f, area, list, panel, |idx, selected| {
        table
            .rows
            .get(idx)
            .map(|row| row_line(row, selected))
            .into_iter()
            .collect()
    });
}

fn header_line(headers: &[&'static str]) -> Line<'static> {
    let mut text = format!(
        "  {:<width$}",
        headers.first().unwrap_or(&""),
        width = LABEL_WIDTH + 7
    );
    for header in headers.iter().skip(1) {
        text.push_str(&format!("{:>w$}", header, w = COLUMN_WIDTH));
    }
    Line::from(Span::styled(text, Style::default().fg(LABEL_TEXT)))
}

fn footer_line(text: &str) -> Line<'static> {
    Line::from(Span::styled(
        format!("  {text}"),
        Style::default().fg(HIGHLIGHT_TEXT),
    ))
}

fn row_line(row: &ReportRow, selected: bool) -> Line<'static> {
    let base = row_style(selected);
    let emphasis = match row.kind {
        RowKind::Header | RowKind::Total => Modifier::BOLD,
        RowKind::Account | RowKind::Subtotal => Modifier::empty(),
    };
    let account = row.account.map_or(String::new(), |a| a.to_string());
    let mut spans = vec![
        Span::styled(format!("  {account:<6}"), base.fg(Color::Cyan)),
        Span::styled(
            format!(
                "{:<w$}",
                truncate(&row.label, LABEL_WIDTH),
                w = LABEL_WIDTH + 1
            ),
            base.fg(NORMAL_TEXT).add_modifier(emphasis),
        ),
    ];
    for column in &row.columns {
        spans.push(Span::styled(
            format!("{column:>w$}", w = COLUMN_WIDTH),
            base.fg(HIGHLIGHT_TEXT).add_modifier(emphasis),
        ));
    }
    Line::from(spans)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fmt_amount_swedish_grouping_and_negative() {
        let amount: Amount = "-1234567.50".parse().unwrap();
        assert_eq!(fmt_amount(amount), "-1 234 567,50");
    }
}
