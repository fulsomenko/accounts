use accounting_domain::reports::{presented, Huvudbok};
use accounting_domain::voucher::PostedVoucher;

use crate::output::{print_lines, truncate};

pub(crate) fn print_huvudbok(book: &Huvudbok) {
    println!(
        "HUVUDBOK  {} {}  {}  -  {}",
        book.account, book.name, book.range.start, book.range.end
    );
    println!("{}", "=".repeat(90));
    println!("Ingående balans: {}", presented(book.account, book.opening));
    println!(
        "{:<11} {:<8} {:<30} {:>12} {:>12} {:>12}",
        "Date", "Voucher", "Text", "Debit", "Credit", "Balance"
    );
    for row in &book.rows {
        println!(
            "{:<11} {:<8} {:<30} {:>12} {:>12} {:>12}",
            row.date.to_string(),
            row.number.to_string(),
            truncate(&row.text, 30),
            row.debit,
            row.credit,
            presented(book.account, row.balance)
        );
    }
    println!("Utgående balans: {}", presented(book.account, book.closing));
}

pub(crate) fn print_voucher_blocks(title: &str, vouchers: &[PostedVoucher]) {
    println!("{title}");
    println!("{}", "=".repeat(60));
    for v in vouchers {
        println!("\n{}  {}  {}", v.number(), v.date(), v.description());
        print_lines(v.lines());
    }
}
