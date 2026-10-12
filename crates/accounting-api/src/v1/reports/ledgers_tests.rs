use super::super::testing::{day, ledger};
use super::*;

#[test]
fn test_balances_dto_rows_ascending_internal_sign() {
    let l = ledger();
    let balances = l.view().account_balances(day(1, 31)).unwrap();
    let dto = BalancesDto::from(&balances);
    assert_eq!(
        dto.rows,
        vec![
            BalanceRowDto {
                account: 1930,
                balance: Amount::from_ore(100_000)
            },
            BalanceRowDto {
                account: 2081,
                balance: Amount::from_ore(-100_000)
            },
        ]
    );
    let value = serde_json::to_value(&dto).unwrap();
    assert_eq!(value["rows"][1]["balance"], "-1000.00");
    assert_eq!(value["as_of"], "2024-01-31");
}

#[test]
fn test_saldobalans_dto_mirrors_domain_totals() {
    let l = ledger();
    let domain = l.view().saldobalans(&l.years[0]);
    let dto = SaldobalansDto::from(&domain);
    assert_eq!(dto.total_debit, domain.total_debit);
    assert_eq!(dto.total_credit, domain.total_credit);
    assert_eq!(dto.rows.len(), domain.rows.len());
    assert_eq!(dto.rows[0].account, 1930);
    assert_eq!(dto.rows[0].name, "Bank");
    assert_eq!(
        dto.range,
        DateRangeDto {
            start: day(1, 1),
            end: day(12, 31)
        }
    );
}

#[test]
fn test_huvudbok_dto_keeps_running_balance() {
    let l = ledger();
    let account = accounting_domain::AccountNumber::new(1930).unwrap();
    let domain = l.view().huvudbok(account, l.range()).unwrap();
    let dto = HuvudbokDto::from(&domain);
    let balances: Vec<Amount> = dto.rows.iter().map(|r| r.balance).collect();
    assert_eq!(
        balances,
        [Amount::from_ore(100_000), Amount::from_ore(225_000)]
    );
    assert_eq!(dto.closing, Amount::from_ore(225_000));
    assert_eq!(dto.rows[0].number.display, "A1");
}

#[test]
fn test_grundbok_dto_keeps_voucher_order() {
    let l = ledger();
    let vouchers = l.view().grundbok(l.range());
    let dto = GrundbokDto::new(&l.range(), &vouchers);
    let displays: Vec<&str> = dto
        .vouchers
        .iter()
        .map(|v| v.number.display.as_str())
        .collect();
    assert_eq!(displays, ["A1", "A2"]);
}
