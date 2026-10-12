mod misc;
mod moms_ruta;
mod vat_code;

pub use misc::{AccountClassDto, FiscalYearStatusDto, RrSectionDto, VatPeriodDto};
pub use moms_ruta::MomsRutaDto;
pub use vat_code::VatCodeDto;

/// Generates exhaustive `From` impls in both directions between a domain enum and its wire mirror.
macro_rules! mirror_both {
    ($domain:ident, $dto:ident { $($variant:ident),+ $(,)? }) => {
        impl From<$domain> for $dto {
            fn from(value: $domain) -> Self {
                match value { $($domain::$variant => $dto::$variant),+ }
            }
        }

        impl From<$dto> for $domain {
            fn from(value: $dto) -> Self {
                match value { $($dto::$variant => $domain::$variant),+ }
            }
        }
    };
}

/// Generates the exhaustive domain-to-wire `From` for output-only enums.
macro_rules! mirror_out {
    ($domain:ident, $dto:ident { $($variant:ident),+ $(,)? }) => {
        impl From<$domain> for $dto {
            fn from(value: $domain) -> Self {
                match value { $($domain::$variant => $dto::$variant),+ }
            }
        }
    };
}

pub(crate) use mirror_both;
pub(crate) use mirror_out;
