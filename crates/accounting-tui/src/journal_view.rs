pub use crate::journal_form::{FormFocus, FormMode, JournalCreateForm, LineField, Side};
use accounting_core::Decimal;
use accounting_domain::{AccountBalance, JournalEntry};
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

pub fn render_journal_list(
    f: &mut Frame,
    area: Rect,
    entries: &[JournalEntry],
    wip: Option<&JournalCreateForm>,
    list: &ListComponent,
) {
    let panel = PanelConfig::new("Journal Entries").focused(true);
    let inner = panel.block().inner(area);
    let adjusted_viewport = list.get_adjusted_viewport_height(inner.height as usize);
    let info = list.get_render_info(adjusted_viewport);

    let mut lines: Vec<Line> = Vec::new();

    lines.extend(render_above_indicator(
        info.show_above_indicator,
        info.items_above,
        "entry",
    ));

    for idx in &info.visible_indices {
        let is_selected = list.get_selected_index() == Some(*idx);
        let bg = if is_selected {
            Style::default().bg(SELECTED_BG)
        } else {
            Style::default()
        };

        if let Some(form) = wip.filter(|_| *idx == 0) {
            let desc = if form.description.is_empty() {
                "(no description)"
            } else {
                &form.description
            };
            lines.push(Line::from(vec![
                Span::styled(format!("{:<10} ", "[WIP]"), bg.fg(Color::Yellow)),
                Span::styled(format!("{:<12} ", form.date), bg.fg(LABEL_TEXT)),
                Span::styled(format!("{:<35}", truncate(desc, 35)), bg.fg(LABEL_TEXT)),
                Span::styled("in progress  ", bg.fg(Color::Yellow)),
                Span::styled(
                    format!(
                        "DR {:.2} / CR {:.2}",
                        form.debit_total(),
                        form.credit_total()
                    ),
                    bg.fg(LABEL_TEXT),
                ),
            ]));
            if is_selected {
                lines.push(Line::from(Span::styled(
                    "    (press n to resume)",
                    Style::default().fg(LABEL_TEXT),
                )));
            }
            continue;
        }

        let entry_idx = if wip.is_some() { idx - 1 } else { *idx };
        let e = &entries[entry_idx];
        let status_color = match e.status.to_string().as_str() {
            "draft" => Color::Yellow,
            "posted" => Color::Green,
            "reversed" => LABEL_TEXT,
            _ => NORMAL_TEXT,
        };
        lines.push(Line::from(vec![
            Span::styled(format!("{:<10} ", e.voucher_number), bg.fg(Color::Cyan)),
            Span::styled(format!("{:<12} ", e.entry_date), bg.fg(LABEL_TEXT)),
            Span::styled(
                format!("{:<35}", truncate(&e.description, 35)),
                bg.fg(NORMAL_TEXT),
            ),
            Span::styled(format!("{:<8} ", e.status), bg.fg(status_color)),
            Span::styled(
                format!("{:>12.2} SEK", e.total_amount),
                bg.fg(HIGHLIGHT_TEXT),
            ),
        ]));

        if is_selected {
            for line in &e.lines {
                let (side, amt) = if !line.debit_amount.is_zero() {
                    ("DR", line.debit_amount)
                } else {
                    ("CR", line.credit_amount)
                };
                let side_color = if side == "DR" {
                    Color::Cyan
                } else {
                    Color::Yellow
                };
                lines.push(Line::from(vec![
                    Span::raw("    "),
                    Span::styled(format!("{:<3}", side), Style::default().fg(side_color)),
                    Span::styled(
                        format!("{:>6}  ", line.account_number),
                        Style::default().fg(LABEL_TEXT),
                    ),
                    Span::styled(
                        format!("{:<32}", truncate(&line.account_name, 32)),
                        Style::default().fg(NORMAL_TEXT),
                    ),
                    Span::styled(
                        format!("{:>12.2}", amt),
                        Style::default().fg(HIGHLIGHT_TEXT),
                    ),
                ]));
            }
        }
    }

    lines.extend(render_below_indicator(
        info.show_below_indicator,
        info.items_below,
        "entry",
    ));
    if entries.is_empty() && wip.is_none() {
        lines.push(Line::from(Span::styled(
            "  No journal entries",
            Style::default().fg(LABEL_TEXT),
        )));
    }
    f.render_widget(
        List::new(lines.into_iter().map(ListItem::new).collect::<Vec<_>>()).block(panel.block()),
        area,
    );
}

pub fn render_journal_create(
    f: &mut Frame,
    area: Rect,
    form: &JournalCreateForm,
    balances: &[AccountBalance],
) {
    let title = match form.mode {
        FormMode::Normal => "New Journal Entry  -- NORMAL --",
        FormMode::Insert => "New Journal Entry  -- INSERT --",
    };
    let panel = PanelConfig::new(title).focused(true);
    let inner = panel.block().inner(area);
    let mut lines: Vec<Line> = Vec::new();

    let field = |label: &str, value: &str, active: bool| {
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
    };

    lines.push(field("Date:", &form.date, form.focused == FormFocus::Date));
    lines.push(field(
        "Description:",
        &form.description,
        form.focused == FormFocus::Description,
    ));
    lines.push(field(
        "Created by:",
        &form.created_by,
        form.focused == FormFocus::CreatedBy,
    ));
    lines.push(Line::raw(""));
    lines.push(Line::from(Span::styled(
        format!(
            "  {:<8}  {:<4}  {:<12}  {:<30}  {}",
            "Account", "D/C", "Amount", "Name", "Balance"
        ),
        Style::default().fg(LABEL_TEXT),
    )));

    for (i, line) in form.lines.iter().enumerate() {
        let acct_active = form.focused == FormFocus::Line(i, LineField::Account);
        let side_active = form.focused == FormFocus::Line(i, LineField::Side);
        let amt_active = form.focused == FormFocus::Line(i, LineField::Amount);

        let acct_style = if acct_active {
            Style::default().bg(SELECTED_BG).fg(NORMAL_TEXT)
        } else {
            Style::default().fg(Color::Cyan)
        };
        let side_style = if side_active {
            Style::default().bg(SELECTED_BG).fg(Color::Yellow)
        } else {
            Style::default().fg(Color::Yellow)
        };
        let amt_invalid = !line.amount.is_empty() && !line.amount_valid();
        let amt_color = if amt_invalid { Color::Red } else { NORMAL_TEXT };
        let amt_style = if amt_active {
            Style::default().bg(SELECTED_BG).fg(amt_color)
        } else {
            Style::default().fg(amt_color)
        };

        let resolved = line
            .resolved_name
            .as_deref()
            .unwrap_or(if line.account.is_empty() { "" } else { "?" });
        let name_color = if !line.account.is_empty() && line.resolved_name.is_none() {
            Color::Red
        } else {
            LABEL_TEXT
        };

        let balance_spans: Vec<Span> = match line
            .account
            .parse::<u32>()
            .ok()
            .and_then(|num| balances.iter().find(|b| b.account_number == num))
        {
            None => vec![],
            Some(b) => {
                let current = b.current_balance;
                match line.amount.parse::<Decimal>() {
                    Ok(amt) if amt > Decimal::ZERO => {
                        let projected = match line.side {
                            Side::Debit => current + amt,
                            Side::Credit => current - amt,
                        };
                        let proj_color = if projected >= Decimal::ZERO {
                            HIGHLIGHT_TEXT
                        } else {
                            Color::Red
                        };
                        vec![
                            Span::styled(
                                format!("{:.2}", current),
                                Style::default().fg(LABEL_TEXT),
                            ),
                            Span::styled(" → ", Style::default().fg(LABEL_TEXT)),
                            Span::styled(
                                format!("{:.2}", projected),
                                Style::default().fg(proj_color),
                            ),
                        ]
                    }
                    _ => vec![Span::styled(
                        format!("{:.2}", current),
                        Style::default().fg(LABEL_TEXT),
                    )],
                }
            }
        };

        let mut row = vec![
            Span::raw("  "),
            Span::styled(format!("{:<8}", line.account), acct_style),
            if acct_active {
                Span::styled("█", acct_style)
            } else {
                Span::raw("  ")
            },
            Span::styled(format!("[{}]", line.side.label()), side_style),
            Span::raw("  "),
            Span::styled(format!("{:<12}", line.amount), amt_style),
            if amt_active {
                Span::styled("█", amt_style)
            } else {
                Span::raw("  ")
            },
            Span::styled(
                format!("  {:<30}", truncate(resolved, 30)),
                Style::default().fg(name_color),
            ),
        ];
        row.extend(balance_spans);
        lines.push(Line::from(row));

        // Inline account suggestions for this line
        if acct_active && form.has_suggestions() {
            for (si, (num, name)) in form.suggestions.iter().enumerate() {
                let is_cur = si == form.suggestion_cursor;
                let sty = if is_cur {
                    Style::default().bg(SELECTED_BG).fg(HIGHLIGHT_TEXT)
                } else {
                    Style::default().fg(LABEL_TEXT)
                };
                let pfx = if is_cur { "▸" } else { " " };
                lines.push(Line::from(Span::styled(
                    format!("      {} {:>6}  {}", pfx, num, name),
                    sty,
                )));
            }
        }
    }

    lines.push(Line::raw(""));
    let dr = form.debit_total();
    let cr = form.credit_total();
    let diff = dr - cr;
    let (bal_text, bal_style) = if form.is_balanced() {
        (
            format!("  Debits: {:.2}  Credits: {:.2}  ✓ Balanced", dr, cr),
            Style::default().fg(Color::Green),
        )
    } else if diff > Decimal::ZERO {
        (
            format!("  Debits: {:.2}  Credits: {:.2}  ↑ +{:.2}", dr, cr, diff),
            Style::default().fg(Color::Red),
        )
    } else {
        (
            format!("  Debits: {:.2}  Credits: {:.2}  ↓ {:.2}", dr, cr, diff),
            Style::default().fg(Color::Red),
        )
    };
    lines.push(Line::from(Span::styled(bal_text, bal_style)));

    if let Some(err) = &form.error {
        lines.push(Line::raw(""));
        lines.push(Line::from(Span::styled(
            format!("  Error: {}", err),
            Style::default().fg(Color::Red),
        )));
    }

    let used = lines.len();
    for _ in used..inner.height as usize {
        lines.push(Line::raw(""));
    }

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
