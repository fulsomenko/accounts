use crate::output::truncate;
use accounting_domain::moms::Momsdeklaration;
use accounting_domain::reports::{
    BalansRakning, ResultatRakning, RrSection, Saldobalans, StatementLine,
};

pub(crate) fn print_saldobalans(report: &Saldobalans) {
    println!(
        "SALDOBALANS  {}  -  {}",
        report.range.start, report.range.end
    );
    println!("{}", "=".repeat(95));
    println!(
        "{:<8} {:<30} {:>12} {:>12} {:>12} {:>12}",
        "Account", "Name", "Opening", "Debit", "Credit", "Closing"
    );
    println!("{}", "-".repeat(95));
    for row in &report.rows {
        println!(
            "{:<8} {:<30} {:>12} {:>12} {:>12} {:>12}",
            row.account.to_string(),
            truncate(&row.name, 30),
            row.opening,
            row.debit,
            row.credit,
            row.closing
        );
    }
    println!("{}", "-".repeat(95));
    println!(
        "{:<39} {:>12} {:>12} {:>12}",
        "TOTALS", "", report.total_debit, report.total_credit
    );
}

fn print_statement_lines(lines: &[StatementLine]) {
    for line in lines {
        println!(
            "  {:<8} {:<35} {:>12}",
            line.account.to_string(),
            truncate(&line.name, 35),
            line.amount
        );
    }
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

pub(crate) fn print_resultatrakning(report: &ResultatRakning) {
    println!(
        "RESULTATRÄKNING  {}  -  {}",
        report.range.start, report.range.end
    );
    println!("{}", "=".repeat(60));
    for block in &report.blocks {
        println!("\n{}", section_title(block.section));
        print_statement_lines(&block.lines);
        println!("  Summa: {}", block.total);
    }
    println!("\nRörelseresultat: {}", report.rorelseresultat);
    println!(
        "Resultat efter finansiella poster: {}",
        report.resultat_efter_finansiella_poster
    );
    println!("Resultat före skatt: {}", report.resultat_fore_skatt);
    println!("Årets resultat: {}", report.arets_resultat);
}

pub(crate) fn print_balansrakning(report: &BalansRakning) {
    println!("BALANSRÄKNING  {}", report.as_of);
    println!("{}", "=".repeat(60));
    println!("\nTillgångar");
    print_statement_lines(&report.assets);
    println!("Summa tillgångar: {}", report.total_assets);
    println!("\nEget kapital");
    print_statement_lines(&report.equity);
    println!("  Årets resultat: {}", report.arets_resultat);
    println!(
        "  Tidigare års ej bokförda resultat: {}",
        report.prior_years_unbooked_result
    );
    println!("Summa eget kapital: {}", report.total_equity);
    println!("\nSkulder");
    print_statement_lines(&report.liabilities);
    println!("Summa skulder: {}", report.total_liabilities);
    println!(
        "\nSumma eget kapital och skulder: {}",
        report.total_equity + report.total_liabilities
    );
    if !report.is_balanced() {
        println!("Differens: {}", report.difference());
    }
}

pub(crate) fn print_moms(report: &Momsdeklaration) {
    println!(
        "MOMSDEKLARATION  {}  -  {}",
        report.period.start, report.period.end
    );
    println!("{}", "=".repeat(50));
    for (ruta, amount) in &report.boxes {
        println!("Ruta {:02}: {:>14}", ruta.code(), amount);
    }
    println!("Ruta 49: {:>14}", report.box_49);
}
