// Compliance Errors Tests
import { describe, it, expect } from 'vitest';
import {
  ComplianceError,
  ImmutabilityViolationError,
  RetentionViolationError,
  PeriodLockError,
  FiscalYearError,
  SystemDocumentationError,
  TimelinessError,
  CapitalMonitoringError,
  isComplianceError,
  isImmutabilityViolationError,
  isRetentionViolationError,
  isPeriodLockError
} from './ComplianceErrors.js';

describe('ComplianceErrors', () => {
  describe('ImmutabilityViolationError', () => {
    it('should create an error with correct message and context', () => {
      const error = new ImmutabilityViolationError(
        'income',
        'inc-123',
        'Record has posted journal entry'
      );

      expect(error.message).toContain('Cannot delete income inc-123');
      expect(error.message).toContain('Record has posted journal entry');
      expect(error.name).toBe('ImmutabilityViolationError');
      expect(error.context?.recordType).toBe('income');
      expect(error.context?.recordId).toBe('inc-123');
      expect(error.context?.regulation).toBe('Bokföringslagen 7 kap. 7 §');
    });

    it('should be instanceof ComplianceError', () => {
      const error = new ImmutabilityViolationError('expense', 'exp-456', 'test');
      expect(error).toBeInstanceOf(ComplianceError);
      expect(error).toBeInstanceOf(ImmutabilityViolationError);
    });

    it('should provide error details', () => {
      const error = new ImmutabilityViolationError('income', 'inc-789', 'test reason');
      const details = error.getDetails();

      expect(details.name).toBe('ImmutabilityViolationError');
      expect(details.message).toContain('Cannot delete');
      expect(details.context).toBeDefined();
      expect(details.stack).toBeDefined();
    });
  });

  describe('RetentionViolationError', () => {
    it('should create an error with retention period information', () => {
      const fiscalYearEnd = new Date('2020-12-31');
      const retentionEndDate = new Date('2027-12-31');

      const error = new RetentionViolationError(
        'journal_entry',
        'je-123',
        fiscalYearEnd,
        retentionEndDate
      );

      expect(error.message).toContain('journal_entry je-123');
      expect(error.message).toContain('2027-12-31');
      expect(error.message).toContain('7 years');
      expect(error.context?.regulation).toBe('Bokföringslagen 7 kap. 2 §');
      expect(error.context?.retentionYears).toBe(7);
    });
  });

  describe('PeriodLockError', () => {
    it('should create an error with period information', () => {
      const periodStart = new Date('2024-01-01');
      const periodEnd = new Date('2024-01-31');

      const error = new PeriodLockError(
        periodStart,
        periodEnd,
        'create journal entry'
      );

      expect(error.message).toContain('create journal entry');
      expect(error.message).toContain('locked');
      expect(error.context?.periodStart).toBeDefined();
      expect(error.context?.periodEnd).toBeDefined();
      expect(error.context?.operation).toBe('create journal entry');
    });
  });

  describe('FiscalYearError', () => {
    it('should create an error for fiscal year operations', () => {
      const error = new FiscalYearError(
        'fy-2024',
        'close',
        'Trial balance not balanced'
      );

      expect(error.message).toContain('Fiscal year fy-2024');
      expect(error.message).toContain('close failed');
      expect(error.message).toContain('Trial balance not balanced');
      expect(error.context?.fiscalYearId).toBe('fy-2024');
      expect(error.context?.operation).toBe('close');
    });
  });

  describe('SystemDocumentationError', () => {
    it('should create an error for documentation requirements', () => {
      const error = new SystemDocumentationError(
        'Account plan documentation',
        'Missing active accounts'
      );

      expect(error.message).toContain('Account plan documentation');
      expect(error.message).toContain('Missing active accounts');
      expect(error.context?.regulation).toBe('Bokföringslagen 5 kap. 11 §');
    });
  });

  describe('TimelinessError', () => {
    it('should create an error for late bookings', () => {
      const transactionDate = new Date('2024-01-01');
      const bookingDate = new Date('2024-02-15');

      const error = new TimelinessError(
        transactionDate,
        bookingDate,
        30
      );

      expect(error.message).toContain('booked');
      expect(error.message).toContain('days late');
      expect(error.context?.daysLate).toBe(45);
      expect(error.context?.maxDaysLate).toBe(30);
      expect(error.context?.regulation).toBe('Bokföringslagen 5 kap. 2 §');
    });
  });

  describe('CapitalMonitoringError', () => {
    it('should create an error for capital warnings', () => {
      const error = new CapitalMonitoringError(
        0.4, // 40% equity ratio
        100000,
        40000
      );

      expect(error.message).toContain('40.0%');
      expect(error.message).toContain('Kontrollbalansräkning');
      expect(error.context?.requiresKBR).toBe(true);
      expect(error.context?.regulation).toBe('Aktiebolagslagen 25 kap.');
    });

    it('should not require KBR when equity ratio is above 50%', () => {
      const error = new CapitalMonitoringError(
        0.6, // 60% equity ratio
        100000,
        60000
      );

      expect(error.context?.requiresKBR).toBe(false);
    });
  });

  describe('Type Guards', () => {
    it('isComplianceError should return true for compliance errors', () => {
      const error = new ImmutabilityViolationError('test', 'id', 'reason');
      expect(isComplianceError(error)).toBe(true);
    });

    it('isComplianceError should return false for regular errors', () => {
      const error = new Error('regular error');
      expect(isComplianceError(error)).toBe(false);
    });

    it('isImmutabilityViolationError should correctly identify error type', () => {
      const immutabilityError = new ImmutabilityViolationError('test', 'id', 'reason');
      const retentionError = new RetentionViolationError('test', 'id', new Date(), new Date());

      expect(isImmutabilityViolationError(immutabilityError)).toBe(true);
      expect(isImmutabilityViolationError(retentionError)).toBe(false);
    });

    it('isRetentionViolationError should correctly identify error type', () => {
      const retentionError = new RetentionViolationError('test', 'id', new Date(), new Date());
      expect(isRetentionViolationError(retentionError)).toBe(true);
    });

    it('isPeriodLockError should correctly identify error type', () => {
      const periodLockError = new PeriodLockError(new Date(), new Date(), 'test');
      expect(isPeriodLockError(periodLockError)).toBe(true);
    });
  });
});
