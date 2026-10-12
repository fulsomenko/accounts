use accounting_backend::StorageError;
use accounting_core::AccountingError;

#[test]
fn test_storage_not_found_maps_to_accounting_not_found_with_entity_and_id() {
    let e: AccountingError = StorageError::NotFound {
        entity: "voucher",
        id: "7".into(),
    }
    .into();
    assert!(matches!(
        e,
        AccountingError::NotFound { ref entity, ref id } if entity == "voucher" && id == "7"
    ));
}

#[test]
fn test_storage_conflict_maps_to_storage_conflict_preserving_message() {
    let e: AccountingError = StorageError::Conflict("dup".into()).into();
    assert!(matches!(e, AccountingError::StorageConflict { ref message } if message == "dup"));
}

#[test]
fn test_storage_unavailable_maps_with_reason() {
    let e: AccountingError = StorageError::Unavailable("down".into()).into();
    assert!(matches!(e, AccountingError::StorageUnavailable { ref reason } if reason == "down"));
}

#[test]
fn test_storage_corrupt_maps_to_storage_corrupt() {
    let e: AccountingError = StorageError::Corrupt("bad row".into()).into();
    assert!(matches!(e, AccountingError::StorageCorrupt(ref m) if m == "bad row"));
}

#[test]
fn test_storage_unsupported_maps_with_operation_name() {
    let e: AccountingError = StorageError::Unsupported("import_posted").into();
    assert!(
        matches!(e, AccountingError::StorageUnsupported { ref operation } if operation == "import_posted")
    );
}
