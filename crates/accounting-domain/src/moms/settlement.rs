use super::{Momsdeklaration, MOMSFORDRAN, MOMSREDOVISNING, ORESUTJAMNING};
use crate::account_number::AccountNumber;
use crate::clock::Clock;
use crate::codes::SeriesCode;
use crate::ids::VoucherId;
use crate::money::Amount;
use crate::voucher::{DraftVoucher, VoucherLine};

fn offset(account: AccountNumber, amount: Amount) -> VoucherLine {
    if amount.is_positive() {
        VoucherLine::debit(account, amount)
    } else {
        VoucherLine::credit(account, -amount)
    }
}

impl Momsdeklaration {
    /// The momsredovisning voucher dated `period.end`: zeroes every VAT account movement,
    /// books `box_49_kronor()` on 2650 (payable) or 1650 (receivable) and the öre
    /// difference on 3740. `None` when there is nothing to move.
    pub fn settlement_voucher(
        &self,
        id: VoucherId,
        series: SeriesCode,
        clock: &dyn Clock,
    ) -> Option<DraftVoucher> {
        let lines = self.settlement_lines()?;
        if lines.is_empty() {
            return None;
        }
        let text = format!("Momsredovisning {}..{}", self.period.start, self.period.end);
        let mut draft = DraftVoucher::new(id, series, self.period.end, &text, clock);
        draft.lines = lines;
        Some(draft)
    }

    fn settlement_lines(&self) -> Option<Vec<VoucherLine>> {
        let payable = self.box_49_kronor();
        let mut lines: Vec<VoucherLine> = self
            .vat_account_movements
            .iter()
            .map(|(account, movement)| offset(*account, -*movement))
            .collect();
        if payable.is_positive() {
            lines.push(VoucherLine::credit(
                AccountNumber::new(MOMSREDOVISNING).ok()?,
                payable,
            ));
        } else if payable.is_negative() {
            lines.push(VoucherLine::debit(
                AccountNumber::new(MOMSFORDRAN).ok()?,
                -payable,
            ));
        }
        let rounding = self.box_49 - payable;
        if !rounding.is_zero() {
            let account = AccountNumber::new(ORESUTJAMNING).ok()?;
            lines.push(offset(account, -rounding));
        }
        Some(lines)
    }
}
