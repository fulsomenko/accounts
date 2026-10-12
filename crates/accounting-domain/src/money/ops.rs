use super::Amount;
use rust_decimal::Decimal;
use std::iter::Sum;
use std::ops::{Add, AddAssign, Mul, Neg, Sub, SubAssign};

impl Add for Amount {
    type Output = Amount;
    fn add(self, rhs: Amount) -> Amount {
        Amount::normalized(self.0 + rhs.0)
    }
}

impl Sub for Amount {
    type Output = Amount;
    fn sub(self, rhs: Amount) -> Amount {
        Amount::normalized(self.0 - rhs.0)
    }
}

impl Neg for Amount {
    type Output = Amount;
    fn neg(self) -> Amount {
        Amount::normalized(-self.0)
    }
}

impl AddAssign for Amount {
    fn add_assign(&mut self, rhs: Amount) {
        *self = *self + rhs;
    }
}

impl SubAssign for Amount {
    fn sub_assign(&mut self, rhs: Amount) {
        *self = *self - rhs;
    }
}

impl Sum for Amount {
    fn sum<I: Iterator<Item = Amount>>(iter: I) -> Amount {
        iter.fold(Amount::ZERO, Add::add)
    }
}

impl<'a> Sum<&'a Amount> for Amount {
    fn sum<I: Iterator<Item = &'a Amount>>(iter: I) -> Amount {
        iter.copied().sum()
    }
}

/// Full-precision product, rounded once (half away from zero) at the end.
impl Mul<Decimal> for Amount {
    type Output = Amount;
    fn mul(self, rhs: Decimal) -> Amount {
        Amount::new(self.0 * rhs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_and_sub_keep_scale_two() {
        assert_eq!(
            (Amount::from_ore(150) + Amount::from_ore(250)).to_string(),
            "4.00"
        );
        assert_eq!(
            (Amount::from_ore(250) - Amount::from_ore(150)).to_string(),
            "1.00"
        );
    }

    #[test]
    fn test_sub_to_zero_displays_unsigned_zero() {
        assert_eq!(
            (Amount::from_ore(-100) + Amount::from_ore(100)).to_string(),
            "0.00"
        );
        assert_eq!(
            (Amount::from_ore(100) - Amount::from_ore(100)).to_string(),
            "0.00"
        );
    }

    #[test]
    fn test_neg_of_zero_displays_unsigned_zero() {
        assert_eq!((-Amount::ZERO).to_string(), "0.00");
    }

    #[test]
    fn test_sum_of_owned_and_borrowed_iterators_match() {
        let items = vec![
            Amount::from_ore(100),
            Amount::from_ore(250),
            Amount::from_ore(-50),
        ];
        let borrowed: Amount = items.iter().sum();
        let owned: Amount = items.into_iter().sum();
        assert_eq!(borrowed, owned);
        assert_eq!(owned, Amount::from_ore(300));
    }

    #[test]
    fn test_mul_decimal_rounds_once_at_end() {
        assert_eq!(
            Amount::from_ore(9_999) * Decimal::new(25, 2),
            Amount::from_ore(2_500)
        );
        assert_eq!(
            Amount::from_ore(10) * Decimal::new(25, 2),
            Amount::from_ore(3)
        );
    }

    #[test]
    fn test_add_assign_and_sub_assign() {
        let mut a = Amount::from_ore(100);
        a += Amount::from_ore(50);
        assert_eq!(a, Amount::from_ore(150));
        a -= Amount::from_ore(150);
        assert_eq!(a.to_string(), "0.00");
    }
}
