use accounting_domain::chart::Account;
use accounting_domain::reports::{presented, Balances};
use accounting_domain::voucher::{DraftVoucher, PostedVoucher, VoucherLine};
use accounting_domain::Amount;
use accounting_service::AnyVoucher;
use std::io::{self, Write};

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

pub(crate) fn print_accounts(
    out: &mut dyn Write,
    accounts: &[Account],
    balances: Option<&Balances>,
) -> io::Result<()> {
    writeln!(out, "{:<8} {:<45} {:>15}", "Number", "Name", "Balance")?;
    writeln!(out, "{}", "-".repeat(70))?;
    for account in accounts {
        writeln!(
            out,
            "{:<8} {:<45} {:>15}",
            account.number.to_string(),
            truncate(&account.name, 45),
            balance_of(account, balances)
        )?;
    }
    Ok(())
}

pub(crate) fn print_account(
    out: &mut dyn Write,
    account: &Account,
    balances: Option<&Balances>,
) -> io::Result<()> {
    writeln!(out, "{}: {}", account.number, account.name)?;
    writeln!(out, "Active: {}", account.active)?;
    if let Some(sru) = account.sru_code {
        writeln!(out, "SRU: {sru}")?;
    }
    if let Some(vat_box) = account.vat_box {
        writeln!(out, "VAT box: {vat_box}")?;
    }
    let amount = balance_of(account, balances);
    match balances {
        Some(b) => writeln!(out, "Balance as of {}: {amount} SEK", b.as_of())?,
        None => writeln!(out, "Balance: {amount} SEK")?,
    }
    Ok(())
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

pub(crate) fn print_voucher_list(
    out: &mut dyn Write,
    drafts: &[DraftVoucher],
    posted: &[PostedVoucher],
) -> io::Result<()> {
    writeln!(
        out,
        "{:<8} {:<36} {:<11} {:<30} {:<9} {:>12}",
        "Voucher", "Id", "Date", "Description", "Status", "Amount"
    )?;
    writeln!(out, "{}", "-".repeat(110))?;
    for d in drafts {
        print_draft_row(out, d)?;
    }
    for v in posted {
        print_posted_row(out, v)?;
    }
    Ok(())
}

fn print_draft_row(out: &mut dyn Write, d: &DraftVoucher) -> io::Result<()> {
    let total: Amount = d.lines.iter().map(|l| l.debit).sum();
    let (id, date) = (d.id.to_string(), d.date.to_string());
    print_list_row(out, "-", &id, &date, &d.description, "draft", total)
}

fn print_posted_row(out: &mut dyn Write, v: &PostedVoucher) -> io::Result<()> {
    let (number, id, date) = (
        v.number().to_string(),
        v.id().to_string(),
        v.date().to_string(),
    );
    print_list_row(
        out,
        &number,
        &id,
        &date,
        v.description(),
        status_of(v),
        v.total(),
    )
}

fn print_list_row(
    out: &mut dyn Write,
    number: &str,
    id: &str,
    date: &str,
    text: &str,
    status: &str,
    total: Amount,
) -> io::Result<()> {
    writeln!(
        out,
        "{:<8} {:<36} {:<11} {:<30} {:<9} {:>12}",
        number,
        id,
        date,
        truncate(text, 30),
        status,
        total
    )?;
    Ok(())
}

pub(crate) fn print_lines(out: &mut dyn Write, lines: &[VoucherLine]) -> io::Result<()> {
    writeln!(
        out,
        "{:<8} {:>12} {:>12} {:<8}",
        "Account", "Debit", "Credit", "VAT"
    )?;
    for line in lines {
        let vat = line.vat_code.map(|c| c.to_string()).unwrap_or_default();
        writeln!(
            out,
            "{:<8} {:>12} {:>12} {:<8}",
            line.account.to_string(),
            line.debit,
            line.credit,
            vat
        )?;
    }
    Ok(())
}

pub(crate) fn print_posted_summary(out: &mut dyn Write, v: &PostedVoucher) -> io::Result<()> {
    writeln!(
        out,
        "Posted: {} | {} | {} | {}",
        v.number(),
        v.date(),
        v.description(),
        v.id()
    )?;
    print_lines(out, v.lines())?;
    Ok(())
}

pub(crate) fn print_draft_summary(out: &mut dyn Write, d: &DraftVoucher) -> io::Result<()> {
    writeln!(out, "Draft: {} | {} | {}", d.id, d.date, d.description)?;
    Ok(())
}

pub(crate) fn print_voucher(out: &mut dyn Write, voucher: &AnyVoucher) -> io::Result<()> {
    match voucher {
        AnyVoucher::Draft(d) => {
            writeln!(
                out,
                "Draft {} | Series: {} | Date: {}",
                d.id, d.series, d.date
            )?;
            writeln!(out, "Description: {}", d.description)?;
            print_underlag(out, &d.underlag)?;
            print_lines(out, &d.lines)?;
        }
        AnyVoucher::Posted(v) => {
            writeln!(
                out,
                "Voucher: {} ({}) | Date: {} | Status: {}",
                v.number(),
                v.id(),
                v.date(),
                status_of(v)
            )?;
            writeln!(out, "Description: {}", v.description())?;
            writeln!(out, "Posted by: {} at {}", v.posted_by(), v.registered_at())?;
            print_underlag(out, v.underlag())?;
            print_lines(out, v.lines())?;
        }
    }
    Ok(())
}

fn print_underlag(out: &mut dyn Write, underlag: &[String]) -> io::Result<()> {
    if !underlag.is_empty() {
        writeln!(out, "Underlag: {}", underlag.join(", "))?;
    }
    Ok(())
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
