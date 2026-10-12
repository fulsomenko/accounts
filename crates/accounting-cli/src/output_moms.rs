use crate::render::Render;
use accounting_domain::voucher::DraftVoucher;
use accounting_domain::Amount;
use accounting_service::MomsReport;
use std::io::{self, Write};

/// D7's kronor figures are integral, so the decimals are dropped.
fn fmt_kronor(a: Amount) -> String {
    let text = a.to_string();
    text.strip_suffix(".00").unwrap_or(&text).to_string()
}

impl Render for MomsReport {
    fn render_table(&self, out: &mut dyn Write) -> io::Result<()> {
        writeln!(out, "{}", render_moms_report(self))
    }
}

pub(crate) fn render_moms_report(r: &MomsReport) -> String {
    let mut out = vec![
        format!("Momsdeklaration {} ({} - {})", r.period, r.start, r.end),
        format!("{} {}", r.company_name, r.org_number),
        String::new(),
        format!("{:<4}{:>11}  {}", "Ruta", "Kronor", "Beskrivning"),
    ];
    for line in &r.boxes {
        let kronor = fmt_kronor(line.kronor);
        out.push(format!("{:<4}{:>11}  {}", line.code, kronor, line.label));
    }
    let rec = &r.reconciliation;
    out.push(String::new());
    out.push(format!(
        "Avstämning: 26xx netto {}, ruta 49 {}, differens {} ({})",
        rec.vat_range_net,
        rec.box_49,
        rec.difference,
        if rec.reconciled { "OK" } else { "AVVIKER" }
    ));
    if !rec.unmapped_vat_accounts.is_empty() {
        let accounts: Vec<String> = rec
            .unmapped_vat_accounts
            .iter()
            .map(u16::to_string)
            .collect();
        out.push(format!("Okopplade 26xx-konton: {}", accounts.join(", ")));
    }
    out.join("\n")
}

pub(crate) fn render_settlement_draft(d: &DraftVoucher) -> String {
    let mut out = vec![
        format!("Draft: {} | {} | {}", d.id, d.date, d.description),
        format!("{:<8} {:>12} {:>12}", "Account", "Debit", "Credit"),
    ];
    for line in &d.lines {
        out.push(format!(
            "{:<8} {:>12} {:>12}",
            line.account.to_string(),
            line.debit,
            line.credit
        ));
    }
    out.join("\n")
}
