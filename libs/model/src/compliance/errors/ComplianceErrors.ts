/**
 * Compliance Error Types
 * Typed error hierarchy for Swedish accounting compliance operations
 * Follows the SIEError pattern from libs/model/src/sie/types/SIEErrors.ts
 */

/**
 * Base compliance error with context
 */
export abstract class ComplianceError extends Error {
  constructor(
    message: string,
    public readonly context?: Record<string, unknown>
  ) {
    super(message);
    this.name = this.constructor.name;

    // Ensure proper prototype chain for instanceof checks
    Object.setPrototypeOf(this, new.target.prototype);
  }

  /**
   * Get error details for logging
   */
  getDetails(): Record<string, unknown> {
    return {
      name: this.name,
      message: this.message,
      context: this.context,
      stack: this.stack
    };
  }
}

/**
 * Immutability violation error
 * Thrown when attempting to delete or modify records that must remain immutable
 * per Swedish Bokföringslagen (Accounting Act)
 */
export class ImmutabilityViolationError extends ComplianceError {
  constructor(
    recordType: string,
    recordId: string,
    reason: string,
    context?: Record<string, unknown>
  ) {
    const message = `Cannot delete ${recordType} ${recordId}: ${reason}`;
    super(message, {
      ...context,
      recordType,
      recordId,
      reason,
      regulation: 'Bokföringslagen 7 kap. 7 §'
    });
  }
}

/**
 * Retention violation error
 * Thrown when attempting to delete records within the 7-year retention period
 * per Swedish Bokföringslagen
 */
export class RetentionViolationError extends ComplianceError {
  constructor(
    recordType: string,
    recordId: string,
    fiscalYearEnd: Date,
    retentionEndDate: Date,
    context?: Record<string, unknown>
  ) {
    const message = `Cannot delete ${recordType} ${recordId}: Record must be retained until ${retentionEndDate.toISOString().split('T')[0]} (7 years after fiscal year end ${fiscalYearEnd.toISOString().split('T')[0]})`;
    super(message, {
      ...context,
      recordType,
      recordId,
      fiscalYearEnd: fiscalYearEnd.toISOString(),
      retentionEndDate: retentionEndDate.toISOString(),
      regulation: 'Bokföringslagen 7 kap. 2 §',
      retentionYears: 7
    });
  }
}

/**
 * Period lock error
 * Thrown when attempting to modify records in a locked accounting period
 */
export class PeriodLockError extends ComplianceError {
  constructor(
    periodStart: Date,
    periodEnd: Date,
    operation: string,
    context?: Record<string, unknown>
  ) {
    const periodStr = `${periodStart.toISOString().split('T')[0]} to ${periodEnd.toISOString().split('T')[0]}`;
    const message = `Cannot ${operation}: Period ${periodStr} is locked`;
    super(message, {
      ...context,
      periodStart: periodStart.toISOString(),
      periodEnd: periodEnd.toISOString(),
      operation
    });
  }
}

/**
 * Fiscal year error
 * Thrown for fiscal year related compliance issues
 */
export class FiscalYearError extends ComplianceError {
  constructor(
    fiscalYearId: string,
    operation: string,
    reason: string,
    context?: Record<string, unknown>
  ) {
    const message = `Fiscal year ${fiscalYearId} ${operation} failed: ${reason}`;
    super(message, {
      ...context,
      fiscalYearId,
      operation,
      reason
    });
  }
}

/**
 * System documentation error
 * Thrown when system documentation requirements are not met
 */
export class SystemDocumentationError extends ComplianceError {
  constructor(
    requirement: string,
    reason: string,
    context?: Record<string, unknown>
  ) {
    const message = `System documentation requirement not met - ${requirement}: ${reason}`;
    super(message, {
      ...context,
      requirement,
      reason,
      regulation: 'Bokföringslagen 5 kap. 11 §'
    });
  }
}

/**
 * Timeliness error
 * Thrown when bookkeeping timeliness requirements are violated
 * Per Swedish rules: transactions must be booked within reasonable time (löpande bokföring)
 */
export class TimelinessError extends ComplianceError {
  constructor(
    transactionDate: Date,
    bookingDate: Date,
    maxDaysLate: number,
    context?: Record<string, unknown>
  ) {
    const daysLate = Math.floor((bookingDate.getTime() - transactionDate.getTime()) / (1000 * 60 * 60 * 24));
    const message = `Transaction from ${transactionDate.toISOString().split('T')[0]} booked ${daysLate} days late (max allowed: ${maxDaysLate} days)`;
    super(message, {
      ...context,
      transactionDate: transactionDate.toISOString(),
      bookingDate: bookingDate.toISOString(),
      daysLate,
      maxDaysLate,
      regulation: 'Bokföringslagen 5 kap. 2 §'
    });
  }
}

/**
 * Capital monitoring error
 * Thrown when capital status requires attention (KBR - Kontrollbalansräkning)
 */
export class CapitalMonitoringError extends ComplianceError {
  constructor(
    equityRatio: number,
    shareCapital: number,
    totalEquity: number,
    context?: Record<string, unknown>
  ) {
    const message = `Capital warning: Equity ratio is ${(equityRatio * 100).toFixed(1)}% (equity: ${totalEquity}, share capital: ${shareCapital}). Kontrollbalansräkning may be required.`;
    super(message, {
      ...context,
      equityRatio,
      shareCapital,
      totalEquity,
      requiresKBR: equityRatio < 0.5,
      regulation: 'Aktiebolagslagen 25 kap.'
    });
  }
}

/**
 * Type guard for ComplianceError
 */
export const isComplianceError = (error: unknown): error is ComplianceError => {
  return error instanceof ComplianceError;
};

/**
 * Type guard for ImmutabilityViolationError
 */
export const isImmutabilityViolationError = (error: unknown): error is ImmutabilityViolationError => {
  return error instanceof ImmutabilityViolationError;
};

/**
 * Type guard for RetentionViolationError
 */
export const isRetentionViolationError = (error: unknown): error is RetentionViolationError => {
  return error instanceof RetentionViolationError;
};

/**
 * Type guard for PeriodLockError
 */
export const isPeriodLockError = (error: unknown): error is PeriodLockError => {
  return error instanceof PeriodLockError;
};
