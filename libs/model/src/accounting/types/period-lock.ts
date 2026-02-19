/**
 * Period Lock Types
 * Types for locking accounting periods to prevent modifications
 */

/**
 * Accounting period for locking
 */
export interface AccountingPeriod {
  /** Year of the period */
  year: number;
  /** Month of the period (1-12) */
  month: number;
}

/**
 * Period lock status
 */
export type PeriodLockStatus = 'locked' | 'unlocked';

/**
 * Period lock entity
 */
export interface PeriodLock {
  /** Unique identifier */
  id: string;
  /** The locked period */
  period: AccountingPeriod;
  /** Start date of the period */
  periodStart: Date;
  /** End date of the period */
  periodEnd: Date;
  /** Current lock status */
  status: PeriodLockStatus;
  /** When the period was locked */
  lockedAt: Date;
  /** Who locked the period */
  lockedBy: string;
  /** When the period was unlocked (if applicable) */
  unlockedAt?: Date;
  /** Who unlocked the period (if applicable) */
  unlockedBy?: string;
  /** Reason for unlocking (required for audit) */
  unlockReason?: string;
  /** Notes/comments */
  notes?: string;
}

/**
 * Input for locking a period
 */
export interface PeriodLockInput {
  /** The period to lock */
  period: AccountingPeriod;
  /** Who is locking the period */
  lockedBy: string;
  /** Optional notes */
  notes?: string;
}

/**
 * Input for unlocking a period
 */
export interface PeriodUnlockInput {
  /** ID of the period lock to unlock */
  lockId: string;
  /** Who is unlocking the period */
  unlockedBy: string;
  /** Reason for unlocking (required for audit trail) */
  reason: string;
}

/**
 * Result of period lock validation
 */
export interface PeriodLockValidationResult {
  /** Whether the date is in a locked period */
  isLocked: boolean;
  /** The period lock if applicable */
  lock?: PeriodLock;
  /** Period start date */
  periodStart: Date;
  /** Period end date */
  periodEnd: Date;
  /** Message describing the lock status */
  message: string;
}

/**
 * Audit log entry for period lock changes
 */
export interface PeriodLockAuditEntry {
  /** Timestamp of the action */
  timestamp: Date;
  /** Action performed */
  action: 'lock' | 'unlock';
  /** Period affected */
  period: AccountingPeriod;
  /** Who performed the action */
  performedBy: string;
  /** Reason (for unlocks) */
  reason?: string;
}
