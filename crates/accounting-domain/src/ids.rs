/// Declares a `Copy` uuid newtype with serde(transparent), Display, FromStr, From<Uuid> both ways, and `generate(&dyn IdGen)`.
macro_rules! uuid_newtype {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
        #[serde(transparent)]
        pub struct $name(uuid::Uuid);

        impl $name {
            pub fn generate(ids: &dyn $crate::id_gen::IdGen) -> Self {
                Self(ids.next_id())
            }

            pub const fn as_uuid(&self) -> uuid::Uuid {
                self.0
            }
        }

        impl From<uuid::Uuid> for $name {
            fn from(id: uuid::Uuid) -> Self {
                Self(id)
            }
        }

        impl From<$name> for uuid::Uuid {
            fn from(id: $name) -> Self {
                id.0
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                std::fmt::Display::fmt(&self.0, f)
            }
        }

        impl std::str::FromStr for $name {
            type Err = accounting_core::AccountingError;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                uuid::Uuid::parse_str(s.trim())
                    .map(Self)
                    .map_err(|e| accounting_core::AccountingError::InvalidInput {
                        message: format!("invalid {}: {e}", stringify!($name)),
                    })
            }
        }
    };
}

pub(crate) use uuid_newtype;

crate::ids::uuid_newtype!(VoucherId);
crate::ids::uuid_newtype!(FiscalYearId);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::id_gen::SequentialIdGen;

    #[test]
    fn test_uuid_newtype_generate_uses_id_gen() {
        let gen = SequentialIdGen::new();
        let v1 = VoucherId::generate(&gen);
        let fy1 = FiscalYearId::generate(&gen);

        assert_eq!(v1.as_uuid(), uuid::Uuid::from_u128(1));
        assert_eq!(fy1.as_uuid(), uuid::Uuid::from_u128(2));
    }

    #[test]
    fn test_uuid_newtype_serde_transparent_and_from_str_roundtrip() {
        let id = VoucherId::generate(&SequentialIdGen::new());
        let json = serde_json::to_string(&id).unwrap();
        let parsed: VoucherId = serde_json::from_str(&json).unwrap();
        assert_eq!(id, parsed);

        let uuid_str = id.to_string();
        let from_str: VoucherId = uuid_str.parse().unwrap();
        assert_eq!(id, from_str);
    }

    #[test]
    fn test_uuid_newtype_from_str_rejects_garbage() {
        assert!(matches!(
            "nope".parse::<VoucherId>(),
            Err(accounting_core::AccountingError::InvalidInput { .. })
        ));
        assert!(matches!(
            "not-a-uuid".parse::<FiscalYearId>(),
            Err(accounting_core::AccountingError::InvalidInput { .. })
        ));
    }
}
