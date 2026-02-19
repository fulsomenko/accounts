/**
 * Period Lock Service
 * Manages locking of accounting periods to prevent modifications
 * Ensures audit integrity by preventing changes to closed periods
 */

import {
  PeriodLock,
  PeriodLockInput,
  PeriodUnlockInput,
  AccountingPeriod,
  PeriodLockValidationResult,
  PeriodLockAuditEntry
} from '../types/period-lock.js';
import { PeriodLockError } from '../../compliance/errors/ComplianceErrors.js';

// Generate UUID without crypto dependency
function randomUUID(): string {
  return 'xxxxxxxx-xxxx-4xxx-yxxx-xxxxxxxxxxxx'.replace(/[xy]/g, function(c) {
    const r = Math.random() * 16 | 0;
    const v = c == 'x' ? r : (r & 0x3 | 0x8);
    return v.toString(16);
  });
}

export class PeriodLockService {
  private locks: Map<string, PeriodLock> = new Map();
  private auditLog: PeriodLockAuditEntry[] = [];

  /**
   * Lock an accounting period
   */
  async lockPeriod(input: PeriodLockInput): Promise<PeriodLock> {
    const { period, lockedBy, notes } = input;

    // Check if period is already locked
    const existingLock = await this.getLockForPeriod(period);
    if (existingLock && existingLock.status === 'locked') {
      throw new PeriodLockError(
        this.getPeriodStart(period),
        this.getPeriodEnd(period),
        'lock',
        { reason: 'Period is already locked', lockedBy: existingLock.lockedBy }
      );
    }

    const id = randomUUID();
    const periodStart = this.getPeriodStart(period);
    const periodEnd = this.getPeriodEnd(period);

    const lock: PeriodLock = {
      id,
      period,
      periodStart,
      periodEnd,
      status: 'locked',
      lockedAt: new Date(),
      lockedBy
    };

    if (notes) {
      lock.notes = notes;
    }

    this.locks.set(id, lock);

    // Add audit log entry
    this.auditLog.push({
      timestamp: new Date(),
      action: 'lock',
      period,
      performedBy: lockedBy
    });

    return lock;
  }

  /**
   * Unlock an accounting period
   * Requires a reason for the audit trail
   */
  async unlockPeriod(input: PeriodUnlockInput): Promise<PeriodLock> {
    const { lockId, unlockedBy, reason } = input;

    const lock = this.locks.get(lockId);
    if (!lock) {
      throw new Error(`Period lock not found: ${lockId}`);
    }

    if (lock.status !== 'locked') {
      throw new Error(`Period is not currently locked: ${lockId}`);
    }

    // Require a reason for unlocking (audit requirement)
    if (!reason || reason.trim().length === 0) {
      throw new Error('A reason is required for unlocking a period');
    }

    // Update lock status
    const updatedLock: PeriodLock = {
      ...lock,
      status: 'unlocked',
      unlockedAt: new Date(),
      unlockedBy,
      unlockReason: reason
    };

    this.locks.set(lockId, updatedLock);

    // Add audit log entry
    this.auditLog.push({
      timestamp: new Date(),
      action: 'unlock',
      period: lock.period,
      performedBy: unlockedBy,
      reason
    });

    return updatedLock;
  }

  /**
   * Check if a date falls within a locked period
   */
  async isLocked(date: Date): Promise<boolean> {
    const result = await this.validateDate(date);
    return result.isLocked;
  }

  /**
   * Validate if a date is in a locked period
   * Returns detailed information about the lock status
   */
  async validateDate(date: Date): Promise<PeriodLockValidationResult> {
    const period = this.getAccountingPeriod(date);
    const periodStart = this.getPeriodStart(period);
    const periodEnd = this.getPeriodEnd(period);

    const lock = await this.getLockForPeriod(period);

    if (lock && lock.status === 'locked') {
      return {
        isLocked: true,
        lock,
        periodStart,
        periodEnd,
        message: `Period ${period.year}-${period.month.toString().padStart(2, '0')} is locked since ${lock.lockedAt.toISOString().split('T')[0]} by ${lock.lockedBy}`
      };
    }

    return {
      isLocked: false,
      periodStart,
      periodEnd,
      message: `Period ${period.year}-${period.month.toString().padStart(2, '0')} is open for modifications`
    };
  }

  /**
   * Validate that an operation is allowed for a given date
   * Throws PeriodLockError if the period is locked
   */
  async validateOperation(date: Date, operation: string): Promise<void> {
    const result = await this.validateDate(date);

    if (result.isLocked) {
      throw new PeriodLockError(
        result.periodStart,
        result.periodEnd,
        operation,
        {
          lockedBy: result.lock?.lockedBy,
          lockedAt: result.lock?.lockedAt.toISOString()
        }
      );
    }
  }

  /**
   * Get the lock for a specific period
   */
  async getLockForPeriod(period: AccountingPeriod): Promise<PeriodLock | null> {
    for (const lock of this.locks.values()) {
      if (
        lock.period.year === period.year &&
        lock.period.month === period.month
      ) {
        return lock;
      }
    }
    return null;
  }

  /**
   * Get a lock by ID
   */
  async getLock(lockId: string): Promise<PeriodLock | null> {
    return this.locks.get(lockId) || null;
  }

  /**
   * Get all locked periods
   */
  async getLockedPeriods(): Promise<PeriodLock[]> {
    return Array.from(this.locks.values())
      .filter(lock => lock.status === 'locked')
      .sort((a, b) => {
        // Sort by year, then month
        if (a.period.year !== b.period.year) {
          return a.period.year - b.period.year;
        }
        return a.period.month - b.period.month;
      });
  }

  /**
   * Get all period locks (including unlocked)
   */
  async getAllLocks(): Promise<PeriodLock[]> {
    return Array.from(this.locks.values())
      .sort((a, b) => {
        if (a.period.year !== b.period.year) {
          return a.period.year - b.period.year;
        }
        return a.period.month - b.period.month;
      });
  }

  /**
   * Lock all periods up to and including a specific period
   * Useful for year-end closing
   */
  async lockPeriodsUpTo(period: AccountingPeriod, lockedBy: string): Promise<PeriodLock[]> {
    const lockedPeriods: PeriodLock[] = [];

    // Assume we start from the beginning of the year
    for (let month = 1; month <= period.month; month++) {
      const periodToLock: AccountingPeriod = { year: period.year, month };
      const existingLock = await this.getLockForPeriod(periodToLock);

      if (!existingLock || existingLock.status !== 'locked') {
        const lock = await this.lockPeriod({
          period: periodToLock,
          lockedBy,
          notes: `Locked as part of period closing up to ${period.year}-${period.month.toString().padStart(2, '0')}`
        });
        lockedPeriods.push(lock);
      }
    }

    return lockedPeriods;
  }

  /**
   * Get the audit log for period locks
   */
  getAuditLog(period?: AccountingPeriod): PeriodLockAuditEntry[] {
    if (period) {
      return this.auditLog.filter(
        entry =>
          entry.period.year === period.year &&
          entry.period.month === period.month
      );
    }
    return [...this.auditLog];
  }

  /**
   * Get the accounting period for a date
   */
  private getAccountingPeriod(date: Date): AccountingPeriod {
    return {
      year: date.getFullYear(),
      month: date.getMonth() + 1 // JavaScript months are 0-based
    };
  }

  /**
   * Get the start date of a period
   */
  private getPeriodStart(period: AccountingPeriod): Date {
    return new Date(period.year, period.month - 1, 1, 0, 0, 0, 0);
  }

  /**
   * Get the end date of a period
   */
  private getPeriodEnd(period: AccountingPeriod): Date {
    // Last day of the month
    return new Date(period.year, period.month, 0, 23, 59, 59, 999);
  }

  /**
   * Format period as string (YYYY-MM)
   */
  formatPeriod(period: AccountingPeriod): string {
    return `${period.year}-${period.month.toString().padStart(2, '0')}`;
  }

  /**
   * Parse period string to AccountingPeriod
   */
  parsePeriod(periodStr: string): AccountingPeriod {
    const [yearStr, monthStr] = periodStr.split('-');
    const year = parseInt(yearStr ?? '', 10);
    const month = parseInt(monthStr ?? '', 10);

    if (isNaN(year) || isNaN(month) || month < 1 || month > 12) {
      throw new Error(`Invalid period string: ${periodStr}`);
    }

    return { year, month };
  }
}

// Export singleton instance
export const periodLockService = new PeriodLockService();
