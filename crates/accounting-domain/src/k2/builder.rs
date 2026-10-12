use super::model::{Column, Statement, StatementRow};
use crate::money::Amount;
use std::collections::BTreeMap;

pub(super) type Posts = Vec<(&'static str, Option<u8>, Column)>;

pub(super) struct Builder {
    pub(super) rows: Vec<StatementRow>,
    pub(super) zero: Column,
}

impl Builder {
    pub(super) fn new(has_previous: bool) -> Self {
        let previous = has_previous.then_some(Amount::ZERO);
        Builder {
            rows: Vec::new(),
            zero: Column {
                current: Amount::ZERO,
                previous,
            },
        }
    }

    pub(super) fn heading(&mut self, label: &'static str) {
        self.rows.push(StatementRow::Heading(label));
    }

    pub(super) fn sum(&mut self, label: &'static str, value: Column) -> Column {
        self.rows.push(StatementRow::Sum { label, value });
        value
    }

    pub(super) fn posts(&mut self, posts: Vec<(&'static str, Option<u8>, Column)>) -> Column {
        let mut total = self.zero;
        for (label, note, value) in posts.into_iter().filter(|p| !p.2.is_zero()) {
            total = total + value;
            self.rows.push(StatementRow::Post { label, note, value });
        }
        total
    }

    /// Heading, body and Summa row, all dropped when the body renders nothing.
    pub(super) fn group(
        &mut self,
        heading: &'static str,
        sum: Option<&'static str>,
        body: impl FnOnce(&mut Self) -> Column,
    ) -> Column {
        let at = self.rows.len();
        self.heading(heading);
        let total = body(self);
        if self.rows.len() == at + 1 {
            self.rows.pop();
            return self.zero;
        }
        if let Some(label) = sum {
            self.sum(label, total);
        }
        total
    }

    pub(super) fn finish(self) -> Statement {
        Statement { rows: self.rows }
    }
}

pub(super) fn column<K: Ord>(
    cur: &BTreeMap<K, Amount>,
    prev: Option<&BTreeMap<K, Amount>>,
    key: &K,
) -> Column {
    let get = |m: &BTreeMap<K, Amount>| m.get(key).copied().unwrap_or(Amount::ZERO);
    Column {
        current: get(cur),
        previous: prev.map(get),
    }
}
