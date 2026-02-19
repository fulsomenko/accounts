/**
 * Retention Policy Types
 * Types for Swedish 7-year retention requirements per Bokföringslagen
 */

/**
 * Swedish accounting retention period in years
 * Per Bokföringslagen 7 kap. 2 §: 7 years after the end of the fiscal year
 */
export const SWEDISH_RETENTION_YEARS = 7;

/**
 * Record types that are subject to retention requirements
 */
export type RetainableRecordType =
  | 'journal_entry'
  | 'income'
  | 'expense'
  | 'voucher'
  | 'ledger_entry'
  | 'balance_sheet'
  | 'trial_balance'
  | 'annual_report'
  | 'system_documentation';

/**
 * Interface for records that are subject to retention policy
 */
export interface RetainableRecord {
  /** Unique identifier of the record */
  id: string;
  /** Type of the record */
  type: RetainableRecordType;
  /** Date of the transaction or creation */
  transactionDate: Date;
  /** Fiscal year end date this record belongs to */
  fiscalYearEnd: Date;
  /** Whether the record has been posted/finalized */
  isPosted: boolean;
  /** Optional creation timestamp */
  createdAt?: Date;
}

/**
 * Result of retention policy validation
 */
export interface RetentionValidationResult {
  /** Whether the record can be purged */
  canPurge: boolean;
  /** Date until which the record must be retained */
  retentionEndDate: Date;
  /** Days remaining in the retention period */
  daysRemaining: number;
  /** Fiscal year end this record is associated with */
  fiscalYearEnd: Date;
  /** Reason for the decision */
  reason: string;
  /** Applicable regulation */
  regulation: string;
}

/**
 * Retention policy configuration
 */
export interface RetentionPolicyConfig {
  /** Number of years to retain records */
  retentionYears: number;
  /** Whether to allow early purge with explicit override */
  allowEarlyPurgeOverride: boolean;
  /** Record types exempt from retention (if any - typically none in Sweden) */
  exemptRecordTypes: RetainableRecordType[];
}

/**
 * Default Swedish retention policy configuration
 */
export const DEFAULT_RETENTION_CONFIG: RetentionPolicyConfig = {
  retentionYears: SWEDISH_RETENTION_YEARS,
  allowEarlyPurgeOverride: false,
  exemptRecordTypes: []
};

/**
 * Fiscal year information for retention calculations
 */
export interface FiscalYearInfo {
  /** Fiscal year identifier */
  id: string;
  /** Start date of fiscal year */
  startDate: Date;
  /** End date of fiscal year */
  endDate: Date;
  /** Whether the fiscal year is closed */
  isClosed: boolean;
}
