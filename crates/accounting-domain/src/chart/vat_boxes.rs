use crate::account_number::AccountNumber;
use crate::moms::MomsRuta;

/// Momsdeklaration box that a VAT account's period movement is reported in.
pub fn default_vat_box(number: AccountNumber) -> Option<MomsRuta> {
    match number.get() {
        n @ 2610..=2639 => output_vat_box(n),
        2648 => None,
        2640..=2649 => Some(MomsRuta::R48),
        _ => None,
    }
}

fn output_vat_box(n: u16) -> Option<MomsRuta> {
    let [sales, reverse_charge, import] = match (n / 10) % 10 {
        1 => [MomsRuta::R10, MomsRuta::R30, MomsRuta::R60],
        2 => [MomsRuta::R11, MomsRuta::R31, MomsRuta::R61],
        3 => [MomsRuta::R12, MomsRuta::R32, MomsRuta::R62],
        _ => return None,
    };
    match n % 10 {
        4 | 7 => Some(reverse_charge),
        5 => Some(import),
        8 => None,
        _ => Some(sales),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use MomsRuta::*;

    fn n(v: u16) -> AccountNumber {
        AccountNumber::new(v).unwrap()
    }

    #[test]
    fn test_default_vat_box_for_every_bas2026_26xx_account() {
        let table: [(&[u16], Option<MomsRuta>); 17] = [
            (&[2610, 2611, 2612, 2613, 2616], Some(R10)),
            (&[2614], Some(R30)),
            (&[2615], Some(R60)),
            (&[2618], None),
            (&[2620, 2621, 2622, 2623, 2626], Some(R11)),
            (&[2624], Some(R31)),
            (&[2625], Some(R61)),
            (&[2628], None),
            (&[2630, 2631, 2632, 2633, 2636], Some(R12)),
            (&[2634], Some(R32)),
            (&[2635], Some(R62)),
            (&[2638], None),
            (&[2640, 2641, 2642, 2645, 2646, 2647, 2649], Some(R48)),
            (&[2648], None),
            (&[2650], None),
            (&[2660], None),
            (&[2670], None),
        ];
        for (numbers, expected) in table {
            for &num in numbers {
                assert_eq!(default_vat_box(n(num)), expected, "account {num}");
            }
        }
    }

    #[test]
    fn test_default_vat_box_none_outside_26xx() {
        for num in [1650, 1930, 2599, 2700, 3001] {
            assert_eq!(default_vat_box(n(num)), None, "account {num}");
        }
    }
}
