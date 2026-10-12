use crate::voucher_form::VoucherForm;
use accounting_domain::chart::Account;
use accounting_domain::moms::Momsdeklaration;
use accounting_domain::period::FiscalYear;
use accounting_domain::reports::{Balances, Huvudbok, Saldobalans};
use accounting_domain::settings::CompanySettings;
use accounting_domain::voucher::{DraftVoucher, PostedVoucher};
use accounting_domain::AccountNumber;
use kanban_view::ListComponent;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Tab {
    Accounts,
    Vouchers,
    Reports,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ReportTab {
    Saldobalans,
    Moms,
}

#[derive(Default)]
pub(crate) struct AppData {
    pub settings: Option<CompanySettings>,
    pub accounts: Vec<Account>,
    pub balances: Option<Balances>,
    pub drafts: Vec<DraftVoucher>,
    pub posted: Vec<PostedVoucher>,
    pub current_year: Option<FiscalYear>,
    pub saldobalans: Option<Saldobalans>,
    pub moms: Option<Momsdeklaration>,
}

pub(crate) enum ViewMode {
    ChartOfAccounts,
    Huvudbok {
        account: AccountNumber,
        rows: Huvudbok,
    },
    Vouchers {
        wip: Option<VoucherForm>,
    },
    VoucherEdit(VoucherForm),
    Reports {
        tab: ReportTab,
    },
}

pub(crate) struct Lists {
    pub accounts: ListComponent,
    pub huvudbok: ListComponent,
    pub vouchers: ListComponent,
    pub report: ListComponent,
}

impl Default for Lists {
    fn default() -> Self {
        Self {
            accounts: ListComponent::new(false),
            huvudbok: ListComponent::new(false),
            vouchers: ListComponent::new(false),
            report: ListComponent::new(false),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum VoucherRow {
    Wip,
    Draft(usize),
    Posted(usize),
}

/// WIP first (when present), then drafts by date, then posted vouchers in
/// number order.
pub(crate) fn voucher_rows(data: &AppData, has_wip: bool) -> Vec<VoucherRow> {
    rows_for(has_wip, data.drafts.len(), data.posted.len())
}

fn rows_for(has_wip: bool, drafts: usize, posted: usize) -> Vec<VoucherRow> {
    let wip = has_wip.then_some(VoucherRow::Wip);
    wip.into_iter()
        .chain((0..drafts).map(VoucherRow::Draft))
        .chain((0..posted).map(VoucherRow::Posted))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_voucher_rows_wip_first_then_drafts_then_posted() {
        assert_eq!(
            rows_for(true, 2, 3),
            vec![
                VoucherRow::Wip,
                VoucherRow::Draft(0),
                VoucherRow::Draft(1),
                VoucherRow::Posted(0),
                VoucherRow::Posted(1),
                VoucherRow::Posted(2),
            ]
        );
    }

    #[test]
    fn test_voucher_rows_without_wip_starts_with_drafts() {
        assert_eq!(
            rows_for(false, 1, 1),
            vec![VoucherRow::Draft(0), VoucherRow::Posted(0)]
        );
    }

    #[test]
    fn test_voucher_rows_empty_data_has_no_rows() {
        assert!(voucher_rows(&AppData::default(), false).is_empty());
    }
}
