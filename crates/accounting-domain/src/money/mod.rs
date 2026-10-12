use rust_decimal::prelude::ToPrimitive;
use rust_decimal::{Decimal, RoundingStrategy};

mod ops;
mod text;

/// SEK amount, always exactly two decimals (öre). Construction rounds half away from zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Amount(Decimal);

impl Amount {
    /// The zero amount, `0.00`.
    pub const ZERO: Amount = Amount(Decimal::from_parts(0, 0, 0, false, 2));

    /// Rounds `value` half away from zero to two decimals.
    pub fn new(value: Decimal) -> Amount {
        Self::normalized(value.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero))
    }

    /// Builds an amount from an integer number of öre.
    pub fn from_ore(ore: i64) -> Amount {
        Self::normalized(Decimal::new(ore, 2))
    }

    /// `None` only when the amount exceeds the i64 öre range.
    pub fn to_ore(&self) -> Option<i64> {
        (self.0 * Decimal::ONE_HUNDRED).to_i64()
    }

    /// The underlying decimal, always at scale 2.
    pub fn as_decimal(&self) -> Decimal {
        self.0
    }

    /// True for `0.00`.
    pub fn is_zero(&self) -> bool {
        self.0.is_zero()
    }

    /// True for amounts strictly above zero.
    pub fn is_positive(&self) -> bool {
        !self.is_zero() && self.0.is_sign_positive()
    }

    /// True for amounts strictly below zero.
    pub fn is_negative(&self) -> bool {
        !self.is_zero() && self.0.is_sign_negative()
    }

    /// Absolute value.
    pub fn abs(&self) -> Amount {
        Amount(self.0.abs())
    }

    /// Pads to scale 2 and clears the sign of zero, so Display, Eq and Hash agree.
    fn normalized(mut value: Decimal) -> Amount {
        value.rescale(2);
        if value.is_zero() {
            value.set_sign_positive(true);
        }
        Amount(value)
    }
}

impl Default for Amount {
    fn default() -> Self {
        Amount::ZERO
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    fn hash_of(a: &Amount) -> u64 {
        let mut h = DefaultHasher::new();
        a.hash(&mut h);
        h.finish()
    }

    #[test]
    fn test_new_rounds_midpoint_away_from_zero_not_to_even() {
        assert_eq!(Amount::new(Decimal::new(125, 3)), Amount::from_ore(13));
        assert_eq!(Amount::new(Decimal::new(-125, 3)), Amount::from_ore(-13));
        assert_eq!(Amount::new(Decimal::new(135, 3)), Amount::from_ore(14));
    }

    #[test]
    fn test_new_pads_integer_to_two_decimals() {
        assert_eq!(Amount::new(Decimal::new(5, 0)).to_string(), "5.00");
    }

    #[test]
    fn test_from_ore_roundtrips_to_ore() {
        for ore in [123_456, -1, 0] {
            assert_eq!(Amount::from_ore(ore).to_ore(), Some(ore));
        }
    }

    #[test]
    fn test_default_is_zero_with_scale_two() {
        assert_eq!(Amount::default().to_string(), "0.00");
    }

    #[test]
    fn test_is_zero_positive_negative_partition() {
        for ore in [-1, 0, 1] {
            let a = Amount::from_ore(ore);
            let held = [a.is_zero(), a.is_positive(), a.is_negative()];
            assert_eq!(held.iter().filter(|b| **b).count(), 1);
        }
        assert!(Amount::from_ore(-1).is_negative());
        assert!(Amount::from_ore(1).is_positive());
        assert!(Amount::from_ore(0).is_zero());
    }

    #[test]
    fn test_abs_of_negative_is_positive() {
        assert_eq!(Amount::from_ore(-150).abs(), Amount::from_ore(150));
        assert!(Amount::from_ore(-150).abs().is_positive());
    }

    #[test]
    fn test_negative_zero_equals_and_hashes_as_zero() {
        let neg_zero = Amount::new(-Decimal::new(0, 2));
        assert_eq!(neg_zero, Amount::ZERO);
        assert_eq!(hash_of(&neg_zero), hash_of(&Amount::ZERO));
        assert_eq!(neg_zero.to_string(), "0.00");
    }
}
