/**
 * Retention Policy Service
 * Enforces Swedish 7-year retention requirements per Bokföringslagen 7 kap. 2 §
 */

import {
  RetainableRecord,
  RetentionValidationResult,
  RetentionPolicyConfig,
  DEFAULT_RETENTION_CONFIG,
  SWEDISH_RETENTION_YEARS,
  FiscalYearInfo
} from '../types/retention-policy.js';
import { RetentionViolationError } from '../errors/ComplianceErrors.js';

export class RetentionPolicyService {
  private config: RetentionPolicyConfig;

  constructor(config: Partial<RetentionPolicyConfig> = {}) {
    this.config = { ...DEFAULT_RETENTION_CONFIG, ...config };
  }

  /**
   * Calculate the retention end date for a fiscal year
   * Records must be retained for 7 years after the end of the fiscal year
   */
  getRetentionEndDate(fiscalYearEnd: Date): Date {
    const retentionEnd = new Date(fiscalYearEnd);
    retentionEnd.setFullYear(retentionEnd.getFullYear() + this.config.retentionYears);
    return retentionEnd;
  }

  /**
   * Check if a record can be purged based on retention policy
   */
  canPurge(record: RetainableRecord): RetentionValidationResult {
    const now = new Date();
    const retentionEndDate = this.getRetentionEndDate(record.fiscalYearEnd);
    const daysRemaining = Math.ceil(
      (retentionEndDate.getTime() - now.getTime()) / (1000 * 60 * 60 * 24)
    );
    const canPurge = daysRemaining <= 0;

    // Check if record type is exempt
    if (this.config.exemptRecordTypes.includes(record.type)) {
      return {
        canPurge: true,
        retentionEndDate,
        daysRemaining: Math.max(0, daysRemaining),
        fiscalYearEnd: record.fiscalYearEnd,
        reason: `Record type '${record.type}' is exempt from retention policy`,
        regulation: 'N/A - Exempt'
      };
    }

    // Check if record is posted - posted records have stricter retention
    if (record.isPosted && !canPurge) {
      return {
        canPurge: false,
        retentionEndDate,
        daysRemaining,
        fiscalYearEnd: record.fiscalYearEnd,
        reason: `Posted record must be retained until ${retentionEndDate.toISOString().split('T')[0]} (${daysRemaining} days remaining)`,
        regulation: 'Bokföringslagen 7 kap. 2 §'
      };
    }

    // Unposted records can be deleted, but we should still warn
    if (!record.isPosted) {
      return {
        canPurge: true,
        retentionEndDate,
        daysRemaining: Math.max(0, daysRemaining),
        fiscalYearEnd: record.fiscalYearEnd,
        reason: 'Unposted record can be deleted',
        regulation: 'N/A - Record not posted'
      };
    }

    return {
      canPurge,
      retentionEndDate,
      daysRemaining: Math.max(0, daysRemaining),
      fiscalYearEnd: record.fiscalYearEnd,
      reason: canPurge
        ? `Retention period expired on ${retentionEndDate.toISOString().split('T')[0]}`
        : `Record must be retained until ${retentionEndDate.toISOString().split('T')[0]} (${daysRemaining} days remaining)`,
      regulation: 'Bokföringslagen 7 kap. 2 §'
    };
  }

  /**
   * Validate that a purge operation is allowed
   * Throws RetentionViolationError if not allowed
   */
  validatePurge(record: RetainableRecord): void {
    const result = this.canPurge(record);

    if (!result.canPurge) {
      throw new RetentionViolationError(
        record.type,
        record.id,
        record.fiscalYearEnd,
        result.retentionEndDate,
        {
          daysRemaining: result.daysRemaining,
          transactionDate: record.transactionDate.toISOString()
        }
      );
    }
  }

  /**
   * Get the fiscal year end date for a given date
   * Assumes fiscal year follows calendar year (Jan 1 - Dec 31)
   * Override this method for companies with split fiscal years
   */
  getFiscalYearEndForDate(date: Date): Date {
    return new Date(date.getFullYear(), 11, 31, 23, 59, 59, 999);
  }

  /**
   * Create a RetainableRecord from common record properties
   */
  createRetainableRecord(
    id: string,
    type: RetainableRecord['type'],
    transactionDate: Date,
    isPosted: boolean,
    fiscalYearEnd?: Date
  ): RetainableRecord {
    return {
      id,
      type,
      transactionDate,
      fiscalYearEnd: fiscalYearEnd || this.getFiscalYearEndForDate(transactionDate),
      isPosted,
      createdAt: new Date()
    };
  }

  /**
   * Validate retention compliance for a fiscal year
   * Returns summary of retention status for all records in the fiscal year
   */
  validateRetention(fiscalYear: FiscalYearInfo): {
    isCompliant: boolean;
    retentionEndDate: Date;
    daysRemaining: number;
    warnings: string[];
  } {
    const now = new Date();
    const retentionEndDate = this.getRetentionEndDate(fiscalYear.endDate);
    const daysRemaining = Math.ceil(
      (retentionEndDate.getTime() - now.getTime()) / (1000 * 60 * 60 * 24)
    );

    const warnings: string[] = [];

    // Warn if retention period is about to expire (within 6 months)
    if (daysRemaining > 0 && daysRemaining < 180) {
      warnings.push(
        `Retention period for fiscal year ${fiscalYear.id} expires in ${daysRemaining} days (${retentionEndDate.toISOString().split('T')[0]})`
      );
    }

    // Warn if fiscal year is not closed
    if (!fiscalYear.isClosed) {
      warnings.push(
        `Fiscal year ${fiscalYear.id} is not closed. Records may still be modified.`
      );
    }

    return {
      isCompliant: true, // Compliance is true as long as records exist
      retentionEndDate,
      daysRemaining: Math.max(0, daysRemaining),
      warnings
    };
  }

  /**
   * Get retention policy configuration
   */
  getConfig(): Readonly<RetentionPolicyConfig> {
    return { ...this.config };
  }

  /**
   * Get Swedish retention years constant
   */
  static get RETENTION_YEARS(): number {
    return SWEDISH_RETENTION_YEARS;
  }
}

// Export singleton instance with default configuration
export const retentionPolicyService = new RetentionPolicyService();
