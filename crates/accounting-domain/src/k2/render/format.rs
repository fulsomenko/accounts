use crate::k2::model::{Column, Statement, StatementRow};
use crate::money::Amount;
use rust_decimal::RoundingStrategy;

/// Whole kronor, half away from zero, space as thousands separator, "-" before negatives.
pub fn kr(amount: Amount) -> String {
    let rounded = amount
        .as_decimal()
        .round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero);
    if rounded.is_zero() {
        return "0".to_string();
    }
    let digits = rounded.abs().to_string();
    let mut grouped = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            grouped.push(' ');
        }
        grouped.push(c);
    }
    if rounded.is_sign_negative() {
        format!("-{grouped}")
    } else {
        grouped
    }
}

pub fn kr_or_dash(amount: Option<Amount>) -> String {
    amount.map_or_else(|| "-".to_string(), kr)
}

pub fn table_header(first: &str, cells: &[String]) -> String {
    let aligns = vec!["---:"; cells.len()].join("|");
    let head = if first.is_empty() {
        format!("| | {} |", cells.join(" | "))
    } else {
        format!("| {first} | {} |", cells.join(" | "))
    };
    format!("{head}\n|---|{aligns}|")
}

fn cell(value: Column) -> (String, String) {
    (kr(value.current), kr_or_dash(value.previous))
}

fn statement_row(row: &StatementRow) -> String {
    match row {
        StatementRow::Heading(h) => format!("| *{h}* |  |  |  |"),
        StatementRow::Post { label, note, value } => {
            let (cur, prev) = cell(*value);
            let note = note.map(|n| n.to_string()).unwrap_or_default();
            format!("| {label} | {note} | {cur} | {prev} |")
        }
        StatementRow::Sum { label, value } => {
            let (cur, prev) = cell(*value);
            format!("| **{label}** |  | **{cur}** | **{prev}** |")
        }
    }
}

/// `| Post | Not | current | previous |` table of a statement.
pub fn statement_table(statement: &Statement, current: &str, previous: &str) -> String {
    let mut lines = vec![
        format!("| Post | Not | {current} | {previous} |"),
        "|---|---|---:|---:|".to_string(),
    ];
    lines.extend(statement.rows.iter().map(statement_row));
    lines.join("\n")
}
