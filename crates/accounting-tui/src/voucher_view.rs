use crate::app::state::{voucher_rows, AppData, VoucherRow};
use crate::list_panel::{render_list_panel, row_style, ListPanel};
use crate::voucher_form::VoucherForm;
use accounting_domain::voucher::{DraftVoucher, PostedVoucher, VoucherLine};
use accounting_domain::{AccountNumber, Amount};
use kanban_tui::theme::colors::{HIGHLIGHT_TEXT, LABEL_TEXT, NORMAL_TEXT};
use kanban_view::ListComponent;
use ratatui::{
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    Frame,
};

pub fn render_vouchers(
    f: &mut Frame,
    area: Rect,
    data: &AppData,
    wip: Option<&VoucherForm>,
    list: &ListComponent,
) {
    let rows = voucher_rows(data, wip.is_some());
    let trailer = if rows.is_empty() {
        vec![Line::from(Span::styled(
            "  No vouchers",
            Style::default().fg(LABEL_TEXT),
        ))]
    } else {
        vec![]
    };
    let panel = ListPanel {
        title: "Vouchers",
        noun: "voucher",
        header: vec![],
        trailer,
    };
    render_list_panel(f, area, list, panel, |idx, selected| {
        let bg = row_style(selected);
        row_lines(rows.get(idx), data, wip, bg, selected)
    });
}

fn row_lines<'a>(
    row: Option<&VoucherRow>,
    data: &AppData,
    wip: Option<&VoucherForm>,
    bg: Style,
    selected: bool,
) -> Vec<Line<'a>> {
    match row {
        Some(VoucherRow::Wip) => wip
            .map(|form| wip_lines(form, bg, selected))
            .unwrap_or_default(),
        Some(VoucherRow::Draft(i)) => data
            .drafts
            .get(*i)
            .map_or_else(Vec::new, |d| draft_lines(d, data, bg, selected)),
        Some(VoucherRow::Posted(i)) => data
            .posted
            .get(*i)
            .map_or_else(Vec::new, |p| posted_lines(p, data, bg, selected)),
        None => Vec::new(),
    }
}

fn draft_lines<'a>(d: &DraftVoucher, data: &AppData, bg: Style, selected: bool) -> Vec<Line<'a>> {
    let head = head_line(
        "draft",
        d.date,
        &d.description,
        "draft",
        total(&d.lines),
        bg,
    );
    with_detail(head, &d.lines, data, selected)
}

fn posted_lines<'a>(p: &PostedVoucher, data: &AppData, bg: Style, selected: bool) -> Vec<Line<'a>> {
    let number = p.number().to_string();
    let head = head_line(&number, p.date(), p.description(), "posted", p.total(), bg);
    with_detail(head, p.lines(), data, selected)
}

fn wip_lines<'a>(form: &VoucherForm, bg: Style, selected: bool) -> Vec<Line<'a>> {
    let desc = if form.description.is_empty() {
        "(no description)"
    } else {
        &form.description
    };
    let mut out = vec![Line::from(vec![
        Span::styled(format!("{:<10} ", "[WIP]"), bg.fg(Color::Yellow)),
        Span::styled(format!("{:<12} ", form.date), bg.fg(LABEL_TEXT)),
        Span::styled(format!("{:<35}", truncate(desc, 35)), bg.fg(LABEL_TEXT)),
        Span::styled("in progress  ", bg.fg(Color::Yellow)),
        Span::styled(
            format!("DR {} / CR {}", form.debit_total(), form.credit_total()),
            bg.fg(LABEL_TEXT),
        ),
    ])];
    if selected {
        out.push(Line::from(Span::styled(
            "    (press n to resume)",
            Style::default().fg(LABEL_TEXT),
        )));
    }
    out
}

fn total(lines: &[VoucherLine]) -> Amount {
    lines.iter().map(|l| l.debit).sum()
}

fn head_line<'a>(
    label: &str,
    date: chrono::NaiveDate,
    description: &str,
    status: &str,
    amount: Amount,
    bg: Style,
) -> Line<'a> {
    let status_color = if status == "posted" {
        Color::Green
    } else {
        Color::Yellow
    };
    Line::from(vec![
        Span::styled(format!("{:<10} ", label), bg.fg(Color::Cyan)),
        Span::styled(format!("{:<12} ", date), bg.fg(LABEL_TEXT)),
        Span::styled(
            format!("{:<35}", truncate(description, 35)),
            bg.fg(NORMAL_TEXT),
        ),
        Span::styled(format!("{:<8} ", status), bg.fg(status_color)),
        Span::styled(format!("{:>12} SEK", amount), bg.fg(HIGHLIGHT_TEXT)),
    ])
}

fn with_detail<'a>(
    head: Line<'a>,
    lines: &[VoucherLine],
    data: &AppData,
    selected: bool,
) -> Vec<Line<'a>> {
    let mut out = vec![head];
    if selected {
        out.extend(lines.iter().map(|l| detail_line(l, data)));
    }
    out
}

fn detail_line<'a>(line: &VoucherLine, data: &AppData) -> Line<'a> {
    let (side, amount, color) = if line.debit.is_zero() {
        ("CR", line.credit, Color::Yellow)
    } else {
        ("DR", line.debit, Color::Cyan)
    };
    Line::from(vec![
        Span::raw("    "),
        Span::styled(format!("{:<3}", side), Style::default().fg(color)),
        Span::styled(
            format!("{:>6}  ", line.account.to_string()),
            Style::default().fg(LABEL_TEXT),
        ),
        Span::styled(
            format!("{:<32}", truncate(&account_name(data, line.account), 32)),
            Style::default().fg(NORMAL_TEXT),
        ),
        Span::styled(
            format!("{:>12}", amount),
            Style::default().fg(HIGHLIGHT_TEXT),
        ),
    ])
}

fn account_name(data: &AppData, number: AccountNumber) -> String {
    data.accounts
        .iter()
        .find(|a| a.number == number)
        .map(|a| a.name.clone())
        .unwrap_or_default()
}

pub(crate) fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        format!("{}…", s.chars().take(max - 1).collect::<String>())
    }
}
