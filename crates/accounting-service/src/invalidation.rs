/// Which entity kinds a mutation changed. Consumers (the TUI refresh) must
/// destructure it exhaustively so a new kind breaks their build.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Invalidation {
    pub accounts: bool,
    pub settings: bool,
    pub fiscal_years: bool,
    pub drafts: bool,
    pub posted: bool,
    pub audit: bool,
}

impl Invalidation {
    /// Nothing changed.
    pub const NONE: Self = Self {
        accounts: false,
        settings: false,
        fiscal_years: false,
        drafts: false,
        posted: false,
        audit: false,
    };

    /// Every kind changed.
    pub const ALL: Self = Self {
        accounts: true,
        settings: true,
        fiscal_years: true,
        drafts: true,
        posted: true,
        audit: true,
    };

    /// The chart of accounts changed.
    pub const fn accounts() -> Self {
        Self {
            accounts: true,
            audit: true,
            ..Self::NONE
        }
    }

    /// Company settings changed.
    pub const fn settings() -> Self {
        Self {
            settings: true,
            audit: true,
            ..Self::NONE
        }
    }

    /// A fiscal year was added.
    pub const fn fiscal_years() -> Self {
        Self {
            fiscal_years: true,
            audit: true,
            ..Self::NONE
        }
    }

    /// Stored drafts changed.
    pub const fn drafts() -> Self {
        Self {
            drafts: true,
            audit: true,
            ..Self::NONE
        }
    }

    /// A stored draft became a posted voucher.
    pub const fn draft_posted() -> Self {
        Self {
            drafts: true,
            posted: true,
            audit: true,
            ..Self::NONE
        }
    }

    /// A posted voucher was added without touching stored drafts (storno).
    pub const fn posted() -> Self {
        Self {
            posted: true,
            audit: true,
            ..Self::NONE
        }
    }

    /// Field-wise OR of both invalidations.
    pub fn merge(self, other: Self) -> Self {
        let Self {
            accounts,
            settings,
            fiscal_years,
            drafts,
            posted,
            audit,
        } = other;
        Self {
            accounts: self.accounts || accounts,
            settings: self.settings || settings,
            fiscal_years: self.fiscal_years || fiscal_years,
            drafts: self.drafts || drafts,
            posted: self.posted || posted,
            audit: self.audit || audit,
        }
    }

    /// True when nothing is invalidated.
    pub fn is_empty(&self) -> bool {
        *self == Self::NONE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_invalidation_merge_is_fieldwise_or() {
        assert_eq!(
            Invalidation::drafts().merge(Invalidation::posted()),
            Invalidation::draft_posted()
        );
    }

    #[test]
    fn test_invalidation_none_is_empty() {
        assert!(Invalidation::NONE.is_empty());
        assert!(!Invalidation::drafts().is_empty());
    }

    #[test]
    fn test_every_constructor_sets_audit() {
        let all = [
            Invalidation::accounts(),
            Invalidation::settings(),
            Invalidation::fiscal_years(),
            Invalidation::drafts(),
            Invalidation::draft_posted(),
            Invalidation::posted(),
        ];
        assert!(all.iter().all(|i| i.audit));
    }
}
