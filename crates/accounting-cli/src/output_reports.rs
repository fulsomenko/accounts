use crate::output::truncate;
use accounting_domain::moms::Momsdeklaration;
use accounting_domain::reports::{
    BalansRakning, ResultatRakning, RrSection, Saldobalans, SaldobalansRow, StatementLine,
};
use std::io::{self, Write};

pub(crate) fn print_saldobalans(out: &mut dyn Write, report: &Saldobalans) -> io::Result<()> {
    writeln!(
        out,
        "SALDOBALANS  {}  -  {}",
        report.range.start, report.range.end
    )?;
    writeln!(out, "{}", "=".repeat(95))?;
    writeln!(
        out,
        "{:<8} {:<30} {:>12} {:>12} {:>12} {:>12}",
        "Account", "Name", "Opening", "Debit", "Credit", "Closing"
    )?;
    writeln!(out, "{}", "-".repeat(95))?;
    for row in &report.rows {
        print_saldobalans_row(out, row)?;
    }
    writeln!(out, "{}", "-".repeat(95))?;
    writeln!(
        out,
        "{:<39} {:>12} {:>12} {:>12}",
        "TOTALS", "", report.total_debit, report.total_credit
    )?;
    Ok(())
}

fn print_saldobalans_row(out: &mut dyn Write, row: &SaldobalansRow) -> io::Result<()> {
    writeln!(
        out,
        "{:<8} {:<30} {:>12} {:>12} {:>12} {:>12}",
        row.account.to_string(),
        truncate(&row.name, 30),
        row.opening,
        row.debit,
        row.credit,
        row.closing
    )
}

fn print_statement_lines(out: &mut dyn Write, lines: &[StatementLine]) -> io::Result<()> {
    for line in lines {
        writeln!(
            out,
            "  {:<8} {:<35} {:>12}",
            line.account.to_string(),
            truncate(&line.name, 35),
            line.amount
        )?;
    }
    Ok(())
}

fn section_title(section: RrSection) -> &'static str {
    match section {
        RrSection::OperatingIncome => "Rörelsens intäkter",
        RrSection::OperatingExpenses => "Rörelsens kostnader",
        RrSection::FinancialItems => "Finansiella poster",
        RrSection::Appropriations => "Bokslutsdispositioner",
        RrSection::Tax => "Skatt",
    }
}

pub(crate) fn print_resultatrakning(
    out: &mut dyn Write,
    report: &ResultatRakning,
) -> io::Result<()> {
    writeln!(
        out,
        "RESULTATRÄKNING  {}  -  {}",
        report.range.start, report.range.end
    )?;
    writeln!(out, "{}", "=".repeat(60))?;
    for block in &report.blocks {
        writeln!(out, "\n{}", section_title(block.section))?;
        print_statement_lines(out, &block.lines)?;
        writeln!(out, "  Summa: {}", block.total)?;
    }
    writeln!(out, "\nRörelseresultat: {}", report.rorelseresultat)?;
    writeln!(
        out,
        "Resultat efter finansiella poster: {}",
        report.resultat_efter_finansiella_poster
    )?;
    writeln!(out, "Resultat före skatt: {}", report.resultat_fore_skatt)?;
    writeln!(out, "Årets resultat: {}", report.arets_resultat)?;
    Ok(())
}

pub(crate) fn print_balansrakning(out: &mut dyn Write, report: &BalansRakning) -> io::Result<()> {
    writeln!(out, "BALANSRÄKNING  {}", report.as_of)?;
    writeln!(out, "{}", "=".repeat(60))?;
    writeln!(out, "\nTillgångar")?;
    print_statement_lines(out, &report.assets)?;
    writeln!(out, "Summa tillgångar: {}", report.total_assets)?;
    writeln!(out, "\nEget kapital")?;
    print_statement_lines(out, &report.equity)?;
    writeln!(out, "  Årets resultat: {}", report.arets_resultat)?;
    writeln!(
        out,
        "  Tidigare års ej bokförda resultat: {}",
        report.prior_years_unbooked_result
    )?;
    writeln!(out, "Summa eget kapital: {}", report.total_equity)?;
    writeln!(out, "\nSkulder")?;
    print_statement_lines(out, &report.liabilities)?;
    writeln!(out, "Summa skulder: {}", report.total_liabilities)?;
    writeln!(
        out,
        "\nSumma eget kapital och skulder: {}",
        report.total_equity + report.total_liabilities
    )?;
    if !report.is_balanced() {
        writeln!(out, "Differens: {}", report.difference())?;
    }
    Ok(())
}

pub(crate) fn print_moms(out: &mut dyn Write, report: &Momsdeklaration) -> io::Result<()> {
    writeln!(
        out,
        "MOMSDEKLARATION  {}  -  {}",
        report.period.start, report.period.end
    )?;
    writeln!(out, "{}", "=".repeat(50))?;
    for (ruta, amount) in &report.boxes {
        writeln!(out, "Ruta {:02}: {:>14}", ruta.code(), amount)?;
    }
    writeln!(out, "Ruta 49: {:>14}", report.box_49)?;
    Ok(())
}
