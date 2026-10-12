use std::sync::atomic::{AtomicU64, Ordering};
use uuid::Uuid;

/// Port: generates unique identifiers for domain logic.
pub trait IdGen: Send + Sync {
    fn next_id(&self) -> Uuid;
}

/// Test double: generates Uuid::from_u128(1), Uuid::from_u128(2), etc.
#[derive(Debug)]
pub struct SequentialIdGen {
    next: AtomicU64,
}

impl SequentialIdGen {
    /// Creates a generator starting at 1.
    pub fn new() -> SequentialIdGen {
        Self::starting_at(1)
    }

    /// Creates a generator starting at the given value.
    pub fn starting_at(first: u64) -> SequentialIdGen {
        SequentialIdGen {
            next: AtomicU64::new(first),
        }
    }
}

impl Default for SequentialIdGen {
    fn default() -> Self {
        Self::new()
    }
}

impl IdGen for SequentialIdGen {
    fn next_id(&self) -> Uuid {
        let n = self.next.fetch_add(1, Ordering::Relaxed);
        Uuid::from_u128(u128::from(n))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sequential_id_gen_first_id_is_not_nil_and_increments() {
        let gen = SequentialIdGen::new();
        let id1 = gen.next_id();
        let id2 = gen.next_id();

        assert_eq!(id1, Uuid::from_u128(1));
        assert_eq!(id2, Uuid::from_u128(2));
        assert_ne!(id1, Uuid::nil());
    }

    #[test]
    fn test_sequential_id_gen_default() {
        let gen = SequentialIdGen::default();
        let id1 = gen.next_id();
        assert_eq!(id1, Uuid::from_u128(1));
    }

    #[test]
    fn test_sequential_id_gen_is_unique_across_threads() {
        use std::sync::Arc;
        use std::thread;

        let gen = Arc::new(SequentialIdGen::new()) as Arc<dyn IdGen>;
        let mut handles = vec![];

        for _ in 0..4 {
            let gen = Arc::clone(&gen);
            let handle = thread::spawn(move || {
                let mut ids = vec![];
                for _ in 0..1000 {
                    ids.push(gen.next_id());
                }
                ids
            });
            handles.push(handle);
        }

        let mut all_ids = std::collections::HashSet::new();
        for handle in handles {
            let ids = handle.join().unwrap();
            for id in ids {
                all_ids.insert(id);
            }
        }

        assert_eq!(all_ids.len(), 4000);
    }
}
