use super::encoding::to_cp437;
use super::model::{
    BalanceKind, Sie4Account, Sie4Balance, Sie4Document, Sie4Transaction, Sie4Voucher,
};
use crate::money::Amount;
use chrono::NaiveDate;

/// Renders the document as CP437 bytes.
pub fn write_sie4(doc: &Sie4Document) -> Vec<u8> {
    to_cp437(&render(doc))
}

pub(crate) fn render(doc: &Sie4Document) -> String {
    let mut out = String::new();
    render_header(doc, &mut out);
    render_chart(&doc.accounts, &mut out);
    render_balances(&doc.balances, &mut out);
    for voucher in &doc.vouchers {
        render_voucher(voucher, &mut out);
    }
    out
}

fn push_record(out: &mut String, label: &str, fields: &[String]) {
    out.push('#');
    out.push_str(label);
    for field in fields {
        out.push(' ');
        out.push_str(field);
    }
    out.push('\n');
}

fn render_header(doc: &Sie4Document, out: &mut String) {
    push_record(out, "FLAGGA", &["0".into()]);
    let program = [quote(&doc.program_name), quote(&doc.program_version)];
    push_record(out, "PROGRAM", &program);
    push_record(out, "FORMAT", &["PC8".into()]);
    let mut gen = vec![fmt_date(doc.generated_on)];
    gen.extend(doc.generated_by.as_deref().map(quote));
    push_record(out, "GEN", &gen);
    push_record(out, "SIETYP", &["4".into()]);
    push_record(out, "FNAMN", &[quote(&doc.company_name)]);
    if let Some(org) = &doc.org_number {
        push_record(out, "ORGNR", std::slice::from_ref(org));
    }
    if let Some(chart_type) = &doc.chart_type {
        push_record(out, "KPTYP", std::slice::from_ref(chart_type));
    }
    for y in &doc.years {
        let fields = [y.index.to_string(), fmt_date(y.start), fmt_date(y.end)];
        push_record(out, "RAR", &fields);
    }
}

fn render_chart(accounts: &[Sie4Account], out: &mut String) {
    for account in accounts {
        let number = account.number.to_string();
        push_record(out, "KONTO", &[number.clone(), quote(&account.name)]);
        for sru in &account.sru_codes {
            push_record(out, "SRU", &[number.clone(), sru.clone()]);
        }
    }
}

fn render_balances(balances: &[Sie4Balance], out: &mut String) {
    for b in balances {
        let label = match b.kind {
            BalanceKind::Ib => "IB",
            BalanceKind::Ub => "UB",
            BalanceKind::Res => "RES",
        };
        let fields = [
            b.year_index.to_string(),
            b.account.to_string(),
            fmt_amount(b.amount),
        ];
        push_record(out, label, &fields);
    }
}

fn render_voucher(v: &Sie4Voucher, out: &mut String) {
    let number = v.number.map(|n| n.to_string()).unwrap_or_else(|| quote(""));
    let mut fields = vec![v.series.clone(), number, fmt_date(v.date), quote(&v.text)];
    if v.registered_on.is_some() || v.sign.is_some() {
        fields.push(v.registered_on.map_or_else(|| quote(""), fmt_date));
    }
    fields.extend(v.sign.as_deref().map(quote));
    push_record(out, "VER", &fields);
    out.push_str("{\n");
    for t in &v.transactions {
        render_transaction(t, out);
    }
    out.push_str("}\n");
}

fn render_transaction(t: &Sie4Transaction, out: &mut String) {
    let mut fields = vec![
        t.account.to_string(),
        "{}".to_string(),
        fmt_amount(t.amount),
    ];
    if t.date.is_some() || t.text.is_some() {
        fields.push(t.date.map_or_else(|| quote(""), fmt_date));
    }
    fields.extend(t.text.as_deref().map(quote));
    push_record(out, "TRANS", &fields);
}

/// Always-quoted field: control characters become spaces, `\` and `"` are backslash-escaped.
fn quote(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            c if c.is_ascii_control() => out.push(' '),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn fmt_date(d: NaiveDate) -> String {
    d.format("%Y%m%d").to_string()
}

fn fmt_amount(a: Amount) -> String {
    format!("{:.2}", a.as_decimal())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sie4::model::{BalanceKind, Sie4Transaction, Sie4Year};

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    fn amount(s: &str) -> Amount {
        s.parse().unwrap()
    }

    fn voucher(text: Option<&str>) -> Sie4Voucher {
        Sie4Voucher {
            series: "A".into(),
            number: Some(7),
            date: d(2026, 1, 2),
            text: "x".into(),
            registered_on: Some(d(2026, 1, 3)),
            sign: Some("max".into()),
            transactions: vec![Sie4Transaction {
                account: 3001,
                amount: amount("-10"),
                date: None,
                text: text.map(str::to_string),
                has_objects: false,
            }],
        }
    }

    fn doc(vouchers: Vec<Sie4Voucher>) -> Sie4Document {
        Sie4Document {
            program_name: "accounting".into(),
            program_version: "0.1.0".into(),
            generated_on: d(2026, 10, 12),
            generated_by: None,
            company_name: "X AB".into(),
            org_number: None,
            chart_type: None,
            years: vec![Sie4Year {
                index: 0,
                start: d(2026, 1, 1),
                end: d(2026, 12, 31),
            }],
            accounts: vec![],
            balances: vec![Sie4Balance {
                kind: BalanceKind::Ub,
                year_index: 0,
                account: 1930,
                amount: amount("1"),
            }],
            vouchers,
        }
    }

    #[test]
    fn test_quote_escapes_quote_and_backslash() {
        assert_eq!(quote("a\"b\\c"), "\"a\\\"b\\\\c\"");
    }

    #[test]
    fn test_quote_replaces_control_chars_with_space() {
        assert_eq!(quote("a\tb\nc"), "\"a b c\"");
        assert_eq!(quote("a\u{7f}b"), "\"a b\"");
    }

    #[test]
    fn test_fmt_amount_two_decimals_leading_minus() {
        assert_eq!(fmt_amount(amount("25000")), "25000.00");
        assert_eq!(fmt_amount(amount("-50")), "-50.00");
        assert_eq!(fmt_amount(amount("0.5")), "0.50");
    }

    #[test]
    fn test_render_ver_writes_series_number_regdatum_sign() {
        let mut out = String::new();
        render_voucher(&voucher(None), &mut out);
        assert_eq!(
            out,
            "#VER A 7 20260102 \"x\" 20260103 \"max\"\n{\n#TRANS 3001 {} -10.00\n}\n"
        );
    }

    #[test]
    fn test_render_trans_with_text_writes_empty_transdat_placeholder() {
        let mut out = String::new();
        render_voucher(&voucher(Some("t")), &mut out);
        assert!(out.contains("#TRANS 3001 {} -10.00 \"\" \"t\"\n"), "{out}");
    }

    #[test]
    fn test_render_ends_every_record_with_lf() {
        let text = render(&doc(vec![voucher(None)]));
        assert!(text.ends_with("}\n"));
        assert!(!text.contains('\r'));
    }
}
