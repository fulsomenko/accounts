use crate::account_number::AccountNumber;
use crate::chart::bas2026;
use crate::k2::{br_line_for, rr_line_for, BrLine, RrLine, BR_MAP, RR_MAP};

fn hits(n: u16) -> usize {
    let a = AccountNumber::new(n).expect("account");
    usize::from(rr_line_for(a).is_some()) + usize::from(br_line_for(a).is_some())
}

fn unmapped_by_design(n: u16) -> bool {
    matches!(n, 2000..=2080 | 2083..=2084 | 2088..=2089)
}

#[test]
fn test_mapping_covers_every_bas2026_account_exactly_once() {
    for account in bas2026().expect("bas2026") {
        let n = account.number.get();
        if !(1000..=8989).contains(&n) || unmapped_by_design(n) {
            continue;
        }
        assert_eq!(hits(n), 1, "account {n} must map to exactly one line");
    }
}

fn claims(n: u16) -> usize {
    let contains = |ranges: &[crate::k2::LineRange]| ranges.iter().any(|&(a, b)| a <= n && n <= b);
    let rr = RR_MAP.iter().filter(|(_, _, r)| contains(r)).count();
    let br = BR_MAP.iter().filter(|(_, _, _, r)| contains(r)).count();
    rr + br
}

#[test]
fn test_mapping_ranges_never_overlap_and_skip_unmapped() {
    for n in 1000..=8999u16 {
        let expected = usize::from(!unmapped_by_design(n) && n < 8990);
        assert!(claims(n) <= 1, "account {n} is claimed by several lines");
        assert!(
            claims(n) <= expected,
            "account {n} is mapped but must not be"
        );
    }
}

fn rr(n: u16) -> Option<RrLine> {
    rr_line_for(AccountNumber::new(n).expect("account"))
}

fn br(n: u16) -> Option<BrLine> {
    br_line_for(AccountNumber::new(n).expect("account"))
}

#[test]
fn test_mapping_1930_is_kassa_och_bank() {
    assert_eq!(br(1930), Some(BrLine::KassaBank));
}

#[test]
fn test_mapping_2611_is_ovriga_kortfristiga_skulder() {
    assert_eq!(br(2611), Some(BrLine::KsOvriga));
}

#[test]
fn test_mapping_handelsvaror_purchases_4010_and_4980_range() {
    assert_eq!(rr(4010), Some(RrLine::Handelsvaror));
    assert_eq!(rr(4981), Some(RrLine::Handelsvaror));
    assert_eq!(rr(4310), Some(RrLine::RavarorFornodenheter));
}

#[test]
fn test_mapping_2087_is_bunden_overkursfond_and_2089_unmapped() {
    assert_eq!(br(2087), Some(BrLine::BundenOverkursfond));
    assert_eq!(br(2089), None);
}

#[test]
fn test_mapping_every_br_line_has_label_and_group_entry() {
    assert_eq!(BrLine::KassaBank.label(), "Kassa och bank");
    assert_eq!(RrLine::Nettoomsattning.label(), "Nettoomsättning");
    assert!(crate::k2::BR_MAP
        .iter()
        .all(|(_, label, _, _)| !label.is_empty()));
}
