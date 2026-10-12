#[macro_export]
macro_rules! backend_contract_tests {
    ($make:path) => {
        $crate::backend_contract_tests!(@case $make, numbering, contract_post_numbering_is_gap_free_under_concurrency);
        $crate::backend_contract_tests!(@case $make, numbering, contract_post_first_voucher_in_series_gets_seq_one);
        $crate::backend_contract_tests!(@case $make, numbering, contract_post_numbering_is_independent_per_series_and_year);
        $crate::backend_contract_tests!(@case $make, numbering, contract_post_rejected_draft_does_not_consume_a_number);
        $crate::backend_contract_tests!(@case $make, numbering, contract_post_same_draft_twice_returns_conflict_without_consuming_a_number);
        $crate::backend_contract_tests!(@case $make, storno, contract_post_storno_sets_back_pointer_on_original);
        $crate::backend_contract_tests!(@case $make, storno, contract_post_second_storno_of_same_voucher_is_rejected);
        $crate::backend_contract_tests!(@case $make, storno, contract_post_storno_of_unknown_voucher_is_rejected);
        $crate::backend_contract_tests!(@case $make, storno, contract_saved_storno_draft_roundtrips_storno_of);
        $crate::backend_contract_tests!(@case $make, period, contract_post_into_closed_year_is_rejected);
        $crate::backend_contract_tests!(@case $make, period, contract_post_on_or_before_locked_through_is_rejected);
        $crate::backend_contract_tests!(@case $make, period, contract_post_date_outside_any_fiscal_year_is_rejected);
        $crate::backend_contract_tests!(@case $make, period, contract_post_on_inactive_account_is_rejected);
        $crate::backend_contract_tests!(@case $make, audit, contract_post_writes_voucher_posted_event_with_number);
        $crate::backend_contract_tests!(@case $make, audit, contract_storno_writes_posted_and_stornoed_events_in_order);
        $crate::backend_contract_tests!(@case $make, audit, contract_rejected_post_writes_no_audit_event);
        $crate::backend_contract_tests!(@case $make, audit, contract_every_mutation_appends_exactly_its_event);
        $crate::backend_contract_tests!(@case $make, audit, contract_failed_mutation_appends_no_event);
        $crate::backend_contract_tests!(@case $make, audit, contract_list_audit_limit_returns_most_recent_in_ascending_order);
        $crate::backend_contract_tests!(@case $make, audit, contract_list_audit_filters_by_from_and_to);
        $crate::backend_contract_tests!(@case $make, audit, contract_reused_event_id_returns_conflict_and_changes_nothing);
        $crate::backend_contract_tests!(@case $make, drafts, contract_drafts_are_invisible_to_posted_queries);
        $crate::backend_contract_tests!(@case $make, drafts, contract_post_removes_the_stored_draft);
        $crate::backend_contract_tests!(@case $make, drafts, contract_save_draft_replaces_by_id);
        $crate::backend_contract_tests!(@case $make, drafts, contract_save_draft_with_posted_id_returns_conflict);
        $crate::backend_contract_tests!(@case $make, drafts, contract_delete_unknown_draft_returns_not_found);
        $crate::backend_contract_tests!(@case $make, master_data, contract_create_duplicate_account_returns_conflict);
        $crate::backend_contract_tests!(@case $make, master_data, contract_set_account_active_roundtrips);
        $crate::backend_contract_tests!(@case $make, master_data, contract_get_account_and_get_fiscal_year_return_none_for_unknown);
        $crate::backend_contract_tests!(@case $make, master_data, contract_seed_chart_on_non_empty_store_returns_conflict);
        $crate::backend_contract_tests!(@case $make, master_data, contract_list_accounts_is_ordered_by_number);
        $crate::backend_contract_tests!(@case $make, master_data, contract_settings_roundtrip_and_none_before_first_put);
        $crate::backend_contract_tests!(@case $make, master_data, contract_create_overlapping_fiscal_year_returns_conflict);
        $crate::backend_contract_tests!(@case $make, master_data, contract_list_fiscal_years_is_ordered_by_start);
        $crate::backend_contract_tests!(@case $make, queries, contract_list_posted_filters_by_year_series_range_and_account);
        $crate::backend_contract_tests!(@case $make, queries, contract_list_posted_is_ordered_by_date_series_seq);
        $crate::backend_contract_tests!(@case $make, queries, contract_posted_voucher_roundtrips_every_field);
        $crate::backend_contract_tests!(@case $make, queries, contract_probe_succeeds_on_fresh_backend);
        $crate::backend_contract_tests!(@case $make, queries, contract_instance_id_is_stable_and_backend_name_is_set);
        $crate::backend_contract_tests!(@case $make, close_year, contract_close_year_posts_closing_vouchers_and_marks_closed);
        $crate::backend_contract_tests!(@case $make, close_year, contract_close_year_with_draft_in_year_returns_conflict);
        $crate::backend_contract_tests!(@case $make, close_year, contract_close_year_with_stale_count_returns_conflict);
        $crate::backend_contract_tests!(@case $make, close_year, contract_close_year_is_all_or_nothing);
        $crate::backend_contract_tests!(@case $make, close_year, contract_close_year_with_closing_draft_outside_the_year_is_rejected);
    };
    (@case $make:path, $module:ident, $name:ident) => {
        #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
        async fn $name() {
            $crate::contract::$module::$name($make).await;
        }
    };
}

#[macro_export]
macro_rules! backend_import_contract_tests {
    ($make:path) => {
        $crate::backend_contract_tests!(@case $make, import, contract_import_posted_preserves_number_and_registered_at);
        $crate::backend_contract_tests!(@case $make, import, contract_import_posted_rejects_duplicate_number);
        $crate::backend_contract_tests!(@case $make, import, contract_import_posted_rejects_gap);
        $crate::backend_contract_tests!(@case $make, import, contract_import_posted_batch_is_atomic);
        $crate::backend_contract_tests!(@case $make, import, contract_import_posted_rejects_closed_year);
        $crate::backend_contract_tests!(@case $make, import, contract_import_posted_rejects_locked_period);
        $crate::backend_contract_tests!(@case $make, import, contract_import_posted_appends_audit_event_per_voucher);
        $crate::backend_contract_tests!(@case $make, import, contract_import_posted_rejects_already_posted_id);
        $crate::backend_contract_tests!(@case $make, import, contract_post_after_import_continues_sequence);
    };
}
