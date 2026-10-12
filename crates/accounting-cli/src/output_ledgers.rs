use accounting_domain::reports::{presented, Huvudbok, HuvudbokRow};
use accounting_domain::voucher::PostedVoucher;
use std::io::{self, Write};

use crate::output::{print_lines, truncate};

pub(crate) fn print_huvudbok(out: &mut dyn Write, book: &Huvudbok) -> io::Result<()> {
    writeln!(
        out,
        "HUVUDBOK  {} {}  {}  -  {}",
        book.account, book.name, book.range.start, book.range.end
    )?;
    writeln!(out, "{}", "=".repeat(90))?;
    writeln!(
        out,
        "Ingående balans: {}",
        presented(book.account, book.opening)
    )?;
    writeln!(
        out,
        "{:<11} {:<8} {:<30} {:>12} {:>12} {:>12}",
        "Date", "Voucher", "Text", "Debit", "Credit", "Balance"
    )?;
    for row in &book.rows {
        print_huvudbok_row(out, book, row)?;
    }
    writeln!(
        out,
        "Utgående balans: {}",
        presented(book.account, book.closing)
    )?;
    Ok(())
}

fn print_huvudbok_row(out: &mut dyn Write, book: &Huvudbok, row: &HuvudbokRow) -> io::Result<()> {
    writeln!(
        out,
        "{:<11} {:<8} {:<30} {:>12} {:>12} {:>12}",
        row.date.to_string(),
        row.number.to_string(),
        truncate(&row.text, 30),
        row.debit,
        row.credit,
        presented(book.account, row.balance)
    )
}

pub(crate) fn print_voucher_blocks(
    out: &mut dyn Write,
    title: &str,
    vouchers: &[PostedVoucher],
) -> io::Result<()> {
    writeln!(out, "{title}")?;
    writeln!(out, "{}", "=".repeat(60))?;
    for v in vouchers {
        writeln!(out, "\n{}  {}  {}", v.number(), v.date(), v.description())?;
        print_lines(out, v.lines())?;
    }
    Ok(())
}
