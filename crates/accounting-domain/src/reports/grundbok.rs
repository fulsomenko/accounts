use super::{DateRange, LedgerView};
use crate::codes::SeriesCode;
use crate::ids::FiscalYearId;
use crate::voucher::PostedVoucher;

impl<'a> LedgerView<'a> {
    /// Registreringsordning: ordered by (registered_at, number).
    pub fn grundbok(&self, range: DateRange) -> Vec<&'a PostedVoucher> {
        let mut out: Vec<&'a PostedVoucher> = self
            .vouchers
            .iter()
            .filter(|v| range.contains(v.date()))
            .collect();
        out.sort_by(|a, b| (a.registered_at(), a.number()).cmp(&(b.registered_at(), b.number())));
        out
    }

    pub fn verifikationslista(
        &self,
        year: FiscalYearId,
        series: Option<&SeriesCode>,
    ) -> Vec<&'a PostedVoucher> {
        let mut out: Vec<&'a PostedVoucher> = self
            .vouchers
            .iter()
            .filter(|v| v.number().year == year)
            .filter(|v| series.is_none_or(|s| &v.number().series == s))
            .collect();
        out.sort_by(|a, b| {
            (&a.number().series, a.number().seq).cmp(&(&b.number().series, b.number().seq))
        });
        out
    }
}
