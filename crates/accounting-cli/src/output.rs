use accounting_domain::chart::Account;
use accounting_domain::reports::{presented, Balances};
use accounting_domain::voucher::{DraftVoucher, PostedVoucher, VoucherLine};
use accounting_domain::Amount;
use accounting_service::AnyVoucher;

pub(crate) fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    if max == 0 {
        return String::new();
    }
    let mut out: String = s.chars().take(max - 1).collect();
    out.push('…');
    out
}

pub(crate) fn balance_of(account: &Account, balances: Option<&Balances>) -> Amount {
    balances.map_or(Amount::ZERO, |b| {
        presented(account.number, b.get(account.number))
    })
}

pub(crate) fn print_accounts(accounts: &[Account], balances: Option<&Balances>) {
    println!("{:<8} {:<45} {:>15}", "Number", "Name", "Balance");
    println!("{}", "-".repeat(70));
    for account in accounts {
        println!(
            "{:<8} {:<45} {:>15}",
            account.number.to_string(),
            truncate(&account.name, 45),
            balance_of(account, balances)
        );
    }
}

pub(crate) fn print_account(account: &Account, balances: Option<&Balances>) {
    println!("{}: {}", account.number, account.name);
    println!("Active: {}", account.active);
    if let Some(sru) = account.sru_code {
        println!("SRU: {sru}");
    }
    if let Some(vat_box) = account.vat_box {
        println!("VAT box: {vat_box}");
    }
    let amount = balance_of(account, balances);
    match balances {
        Some(b) => println!("Balance as of {}: {amount} SEK", b.as_of()),
        None => println!("Balance: {amount} SEK"),
    }
}

fn status_of(voucher: &PostedVoucher) -> &'static str {
    if voucher.storno_of().is_some() {
        "storno"
    } else if voucher.stornoed_by().is_some() {
        "stornoed"
    } else {
        "posted"
    }
}

pub(crate) fn print_voucher_list(drafts: &[DraftVoucher], posted: &[PostedVoucher]) {
    println!(
        "{:<8} {:<36} {:<11} {:<30} {:<9} {:>12}",
        "Voucher", "Id", "Date", "Description", "Status", "Amount"
    );
    println!("{}", "-".repeat(110));
    for d in drafts {
        let total: Amount = d.lines.iter().map(|l| l.debit).sum();
        print_list_row(
            "-",
            &d.id.to_string(),
            &d.date.to_string(),
            &d.description,
            "draft",
            total,
        );
    }
    for v in posted {
        print_list_row(
            &v.number().to_string(),
            &v.id().to_string(),
            &v.date().to_string(),
            v.description(),
            status_of(v),
            v.total(),
        );
    }
}

fn print_list_row(number: &str, id: &str, date: &str, text: &str, status: &str, total: Amount) {
    println!(
        "{:<8} {:<36} {:<11} {:<30} {:<9} {:>12}",
        number,
        id,
        date,
        truncate(text, 30),
        status,
        total
    );
}

pub(crate) fn print_lines(lines: &[VoucherLine]) {
    println!(
        "{:<8} {:>12} {:>12} {:<8}",
        "Account", "Debit", "Credit", "VAT"
    );
    for line in lines {
        let vat = line.vat_code.map(|c| c.to_string()).unwrap_or_default();
        println!(
            "{:<8} {:>12} {:>12} {:<8}",
            line.account.to_string(),
            line.debit,
            line.credit,
            vat
        );
    }
}

pub(crate) fn print_posted_summary(v: &PostedVoucher) {
    println!(
        "Posted: {} | {} | {} | {}",
        v.number(),
        v.date(),
        v.description(),
        v.id()
    );
    print_lines(v.lines());
}

pub(crate) fn print_draft_summary(d: &DraftVoucher) {
    println!("Draft: {} | {} | {}", d.id, d.date, d.description);
}

pub(crate) fn print_voucher(voucher: &AnyVoucher) {
    match voucher {
        AnyVoucher::Draft(d) => {
            println!("Draft {} | Series: {} | Date: {}", d.id, d.series, d.date);
            println!("Description: {}", d.description);
            print_underlag(&d.underlag);
            print_lines(&d.lines);
        }
        AnyVoucher::Posted(v) => {
            println!(
                "Voucher: {} ({}) | Date: {} | Status: {}",
                v.number(),
                v.id(),
                v.date(),
                status_of(v)
            );
            println!("Description: {}", v.description());
            println!("Posted by: {} at {}", v.posted_by(), v.registered_at());
            print_underlag(v.underlag());
            print_lines(v.lines());
        }
    }
}

fn print_underlag(underlag: &[String]) {
    if !underlag.is_empty() {
        println!("Underlag: {}", underlag.join(", "));
    }
}

#[cfg(test)]
mod tests {
    use super::truncate;

    #[test]
    fn test_truncate_multibyte_name_does_not_panic() {
        let name = "Förutbetalda kostnader och upplupna intäkter";
        for max in 0..=50 {
            assert!(truncate(name, max).chars().count() <= max);
        }
    }

    #[test]
    fn test_truncate_short_string_unchanged() {
        assert_eq!(truncate("Bank", 10), "Bank");
    }

    #[test]
    fn test_truncate_appends_ellipsis_at_max() {
        let out = truncate("Förutbetalda kostnader", 8);
        assert_eq!(out.chars().count(), 8);
        assert!(out.ends_with('…'));
    }
}
