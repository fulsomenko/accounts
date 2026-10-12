use accounting_core::AccountingError;

/// The adapters' internal failure vocabulary; converted to `AccountingError` at the port.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum StorageError {
    #[error("{entity} not found: {id}")]
    NotFound { entity: &'static str, id: String },
    #[error("conflict: {0}")]
    Conflict(String),
    #[error("storage unavailable: {0}")]
    Unavailable(String),
    #[error("storage corrupt: {0}")]
    Corrupt(String),
    #[error("not supported by this backend: {0}")]
    Unsupported(&'static str),
}

pub type StorageResult<T> = Result<T, StorageError>;

impl From<StorageError> for AccountingError {
    fn from(e: StorageError) -> Self {
        match e {
            StorageError::NotFound { entity, id } => AccountingError::NotFound {
                entity: entity.to_owned(),
                id,
            },
            StorageError::Conflict(message) => AccountingError::StorageConflict { message },
            StorageError::Unavailable(reason) => AccountingError::StorageUnavailable { reason },
            StorageError::Corrupt(m) => AccountingError::StorageCorrupt(m),
            StorageError::Unsupported(op) => AccountingError::StorageUnsupported {
                operation: op.to_owned(),
            },
        }
    }
}
