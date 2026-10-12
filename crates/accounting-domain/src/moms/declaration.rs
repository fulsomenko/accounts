use super::boxes::{base_side, kronor, signed, vat_amount_side, BoxSide};
use super::{
    MomsError, MomsReconciliation, MomsRuta, MOMSFORDRAN, MOMSREDOVISNING, ORESUTJAMNING,
    VAT_ACCOUNT_RANGE,
};
use crate::account_number::AccountNumber;
use crate::chart::Account;
use crate::money::Amount;
use crate::reports::{presented, DateRange, LedgerView};
use crate::voucher::{PostedVoucher, VoucherLine};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

const CREDIT_VAT_BOXES: [MomsRuta; 9] = [
    MomsRuta::R10,
    MomsRuta::R11,
    MomsRuta::R12,
    MomsRuta::R30,
    MomsRuta::R31,
    MomsRuta::R32,
    MomsRuta::R60,
    MomsRuta::R61,
    MomsRuta::R62,
];

/// Every SKV box for one period, derived from posted vouchers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Momsdeklaration {
    pub period: DateRange,
    /// Öre precision, every box except 49, zero boxes omitted.
    pub boxes: BTreeMap<MomsRuta, Amount>,
    /// Öre precision: (10+11+12+30+31+32+60+61+62) - 48.
    pub box_49: Amount,
    /// Internal-sign (debit - credit) period movement of every account with a VAT-amount vat_box.
    pub vat_account_movements: BTreeMap<AccountNumber, Amount>,
    /// Credit-positive net movement over 2600..=2649, settlement vouchers excluded.
    pub vat_range_net: Amount,
    /// Accounts in 2600..=2649 with movement in the period but no vat_box.
    pub unmapped_vat_accounts: Vec<AccountNumber>,
}

fn box_49_of(get: impl Fn(MomsRuta) -> Amount) -> Amount {
    let output: Amount = CREDIT_VAT_BOXES.iter().map(|r| get(*r)).sum();
    output - get(MomsRuta::R48)
}

impl Momsdeklaration {
    /// Zero when the box is absent.
    pub fn get(&self, ruta: MomsRuta) -> Amount {
        self.boxes.get(&ruta).copied().unwrap_or(Amount::ZERO)
    }

    /// The box figure in whole kronor, as keyed into Skatteverket.
    pub fn kronor(&self, ruta: MomsRuta) -> Amount {
        kronor(self.get(ruta))
    }

    /// Box 49 computed from the truncated boxes, the figure keyed into Skatteverket.
    pub fn box_49_kronor(&self) -> Amount {
        box_49_of(|r| self.kronor(r))
    }

    pub fn reconciliation(&self) -> MomsReconciliation {
        MomsReconciliation {
            box_49: self.box_49,
            vat_range_net: self.vat_range_net,
            difference: self.vat_range_net - self.box_49,
            unmapped_vat_accounts: self.unmapped_vat_accounts.clone(),
        }
    }
}

fn find(accounts: &[Account], number: AccountNumber) -> Result<&Account, MomsError> {
    accounts
        .iter()
        .find(|a| a.number == number)
        .ok_or(MomsError::UnknownAccount { account: number })
}

fn add_box(boxes: &mut BTreeMap<MomsRuta, Amount>, ruta: MomsRuta, side: BoxSide, l: &VoucherLine) {
    *boxes.entry(ruta).or_default() += signed(l, side);
}

fn collect_vat_amount_boxes(
    account: &Account,
    line: &VoucherLine,
    boxes: &mut BTreeMap<MomsRuta, Amount>,
    movements: &mut BTreeMap<AccountNumber, Amount>,
) -> Result<bool, MomsError> {
    let Some(ruta) = account.vat_box else {
        return Ok(false);
    };
    let side = vat_amount_side(ruta).ok_or(MomsError::NonAmountVatBox {
        account: account.number,
        ruta,
    })?;
    add_box(boxes, ruta, side, line);
    *movements.entry(account.number).or_default() += line.net();
    Ok(true)
}

fn collect_base_boxes(line: &VoucherLine, boxes: &mut BTreeMap<MomsRuta, Amount>) {
    let target = line.vat_code.and_then(|c| c.base_box());
    if let Some((ruta, side)) = target.and_then(|r| base_side(r).map(|s| (r, s))) {
        add_box(boxes, ruta, side, line);
    }
}

#[derive(Default)]
struct Collected {
    boxes: BTreeMap<MomsRuta, Amount>,
    movements: BTreeMap<AccountNumber, Amount>,
    range_net: Amount,
    unmapped: BTreeSet<AccountNumber>,
}

impl Collected {
    fn add(&mut self, account: &Account, line: &VoucherLine) -> Result<(), MomsError> {
        let mapped = collect_vat_amount_boxes(account, line, &mut self.boxes, &mut self.movements)?;
        if !mapped {
            collect_base_boxes(line, &mut self.boxes);
        }
        if VAT_ACCOUNT_RANGE.contains(&line.account.get()) {
            self.range_net += presented(line.account, line.net());
            if !mapped {
                self.unmapped.insert(account.number);
            }
        }
        Ok(())
    }

    fn finish(mut self, period: DateRange) -> Momsdeklaration {
        self.boxes.retain(|_, v| !v.is_zero());
        self.movements.retain(|_, v| !v.is_zero());
        let boxes = &self.boxes;
        let box_49 = box_49_of(|r| boxes.get(&r).copied().unwrap_or(Amount::ZERO));
        Momsdeklaration {
            period,
            box_49,
            boxes: self.boxes,
            vat_account_movements: self.movements,
            vat_range_net: self.range_net,
            unmapped_vat_accounts: self.unmapped.into_iter().collect(),
        }
    }
}

impl<'a> LedgerView<'a> {
    /// Any `DateRange` is accepted; a filed declaration uses a range from `moms_period_containing`.
    pub fn momsdeklaration(&self, period: DateRange) -> Result<Momsdeklaration, MomsError> {
        let mut collected = Collected::default();
        let in_scope = self
            .vouchers
            .iter()
            .filter(|v| period.contains(v.date()) && !is_settlement(v, self.accounts));
        for line in in_scope.flat_map(|v| v.lines()) {
            collected.add(find(self.accounts, line.account)?, line)?;
        }
        Ok(collected.finish(period))
    }
}

/// True for a voucher with a line on 2650 or 1650 whose every line is on 2650, 1650, 3740
/// or an account with a VAT-amount vat_box.
pub(crate) fn is_settlement(voucher: &PostedVoucher, accounts: &[Account]) -> bool {
    let fixed = [MOMSREDOVISNING, MOMSFORDRAN, ORESUTJAMNING];
    let is_fixed = |l: &VoucherLine| fixed.contains(&l.account.get());
    let is_vat = |l: &VoucherLine| {
        accounts
            .iter()
            .find(|a| a.number == l.account)
            .and_then(|a| a.vat_box)
            .is_some_and(|r| r.is_vat_amount_box())
    };
    let settles = voucher
        .lines()
        .iter()
        .any(|l| matches!(l.account.get(), MOMSREDOVISNING | MOMSFORDRAN));
    settles && voucher.lines().iter().all(|l| is_fixed(l) || is_vat(l))
}
