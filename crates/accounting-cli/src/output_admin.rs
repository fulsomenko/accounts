use accounting_domain::audit::AuditEvent;
use accounting_domain::settings::{CompanySettings, VatPeriod};
use std::io::{self, Write};

fn vat_period_label(period: Option<VatPeriod>) -> &'static str {
    match period {
        Some(VatPeriod::Monthly) => "monthly",
        Some(VatPeriod::Quarterly) => "quarterly",
        Some(VatPeriod::Yearly) => "yearly",
        None => "none (momsbefriad)",
    }
}

pub fn print_settings(out: &mut dyn Write, settings: &CompanySettings) -> io::Result<()> {
    writeln!(out, "name: {}", settings.name)?;
    writeln!(out, "org_number: {}", settings.org_number)?;
    writeln!(out, "vat_period: {}", vat_period_label(settings.vat_period))?;
    writeln!(out, "default_series: {}", settings.default_series)?;
    match settings.locked_through() {
        Some(date) => writeln!(out, "locked_through: {date}"),
        None => writeln!(out, "locked_through: -"),
    }
}

pub fn print_audit(out: &mut dyn Write, events: &[AuditEvent]) -> io::Result<()> {
    events.iter().try_for_each(|event| writeln!(out, "{event}"))
}
