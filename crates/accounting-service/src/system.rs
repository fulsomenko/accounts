use accounting_domain::{Clock, IdGen};
use chrono::{DateTime, Utc};
use uuid::Uuid;

/// Production clock reading the system time.
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> DateTime<Utc> {
        Utc::now()
    }
}

/// Production id generator producing random v4 uuids.
pub struct UuidIdGen;

impl IdGen for UuidIdGen {
    fn next_id(&self) -> Uuid {
        Uuid::new_v4()
    }
}
