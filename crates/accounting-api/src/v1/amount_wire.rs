use accounting_domain::Amount;
use serde::de::{self, Visitor};
use serde::{Deserialize, Deserializer, Serializer};
use std::fmt;

const EXPECTED: &str = "amount must be a decimal string like \"1234.50\"";

struct AmountVisitor;

impl Visitor<'_> for AmountVisitor {
    type Value = Amount;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(EXPECTED)
    }

    fn visit_str<E: de::Error>(self, v: &str) -> Result<Amount, E> {
        Amount::from_canonical(v).map_err(|e| E::custom(format!("{EXPECTED}: {e}")))
    }
}

pub fn serialize<S: Serializer>(amount: &Amount, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_str(&amount.to_string())
}

pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Amount, D::Error> {
    d.deserialize_str(AmountVisitor)
}

pub mod option {
    use super::*;

    struct Wire(Amount);

    impl<'de> Deserialize<'de> for Wire {
        fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
            super::deserialize(d).map(Wire)
        }
    }

    pub fn serialize<S: Serializer>(amount: &Option<Amount>, s: S) -> Result<S::Ok, S::Error> {
        match amount {
            Some(a) => s.serialize_str(&a.to_string()),
            None => s.serialize_none(),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Amount>, D::Error> {
        Ok(Option::<Wire>::deserialize(d)?.map(|w| w.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::{Deserialize, Serialize};

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Holder {
        #[serde(with = "super")]
        amount: Amount,
    }

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct OptHolder {
        #[serde(with = "super::option")]
        amount: Option<Amount>,
    }

    #[test]
    fn test_amount_serializes_as_two_decimal_string() {
        let h = Holder {
            amount: Amount::from_ore(123_450),
        };
        assert_eq!(
            serde_json::to_string(&h).unwrap(),
            r#"{"amount":"1234.50"}"#
        );
    }

    #[test]
    fn test_amount_rejects_json_number() {
        let err = serde_json::from_str::<Holder>(r#"{"amount":1234.5}"#).unwrap_err();
        assert!(
            err.to_string()
                .contains("amount must be a decimal string like \"1234.50\""),
            "{err}"
        );
    }

    #[test]
    fn test_amount_rejects_non_canonical_string() {
        for bad in ["12.5", "12,50", "1 234.50", "1234.505"] {
            let json = format!(r#"{{"amount":"{bad}"}}"#);
            assert!(serde_json::from_str::<Holder>(&json).is_err(), "{bad}");
        }
    }

    #[test]
    fn test_negative_amount_round_trips() {
        let json = r#"{"amount":"-250.00"}"#;
        let h: Holder = serde_json::from_str(json).unwrap();
        assert_eq!(h.amount, Amount::from_ore(-25_000));
        assert_eq!(serde_json::to_string(&h).unwrap(), json);
    }

    #[test]
    fn test_optional_amount_null_is_none() {
        let h: OptHolder = serde_json::from_str(r#"{"amount":null}"#).unwrap();
        assert_eq!(h.amount, None);
        assert_eq!(serde_json::to_string(&h).unwrap(), r#"{"amount":null}"#);
        let some: OptHolder = serde_json::from_str(r#"{"amount":"1.00"}"#).unwrap();
        assert_eq!(some.amount, Some(Amount::from_ore(100)));
        assert!(serde_json::from_str::<OptHolder>(r#"{"amount":1}"#).is_err());
    }
}
