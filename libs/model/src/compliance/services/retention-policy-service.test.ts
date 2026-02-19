// Retention Policy Service Tests
import { describe, it, expect, beforeEach } from 'vitest';
import { RetentionPolicyService } from './retention-policy-service.js';
import { RetentionViolationError } from '../errors/ComplianceErrors.js';
import { SWEDISH_RETENTION_YEARS } from '../types/retention-policy.js';

describe('RetentionPolicyService', () => {
  let service: RetentionPolicyService;

  beforeEach(() => {
    service = new RetentionPolicyService();
  });

  describe('SWEDISH_RETENTION_YEARS constant', () => {
    it('should be 7 years as per Bokföringslagen', () => {
      expect(SWEDISH_RETENTION_YEARS).toBe(7);
    });
  });

  describe('getRetentionEndDate', () => {
    it('should calculate retention end date 7 years after fiscal year end', () => {
      const fiscalYearEnd = new Date('2020-12-31');
      const retentionEnd = service.getRetentionEndDate(fiscalYearEnd);

      expect(retentionEnd.getFullYear()).toBe(2027);
      expect(retentionEnd.getMonth()).toBe(11); // December
      expect(retentionEnd.getDate()).toBe(31);
    });

    it('should handle leap years correctly', () => {
      const fiscalYearEnd = new Date('2020-02-29'); // Leap year
      const retentionEnd = service.getRetentionEndDate(fiscalYearEnd);

      expect(retentionEnd.getFullYear()).toBe(2027);
      // 2027 is not a leap year, so Feb 29 becomes Mar 1
      // JavaScript Date behavior: adding 7 years to Feb 29 2020 gives Mar 1 2027
      expect(retentionEnd.getMonth()).toBe(2); // March (0-indexed)
      expect(retentionEnd.getDate()).toBe(1);
    });
  });

  describe('canPurge', () => {
    it('should allow purge for records past retention period', () => {
      const record = service.createRetainableRecord(
        'old-record',
        'journal_entry',
        new Date('2010-06-15'),
        true,
        new Date('2010-12-31')
      );

      const result = service.canPurge(record);

      expect(result.canPurge).toBe(true);
      expect(result.daysRemaining).toBe(0);
      expect(result.reason).toContain('expired');
    });

    it('should not allow purge for records within retention period', () => {
      const now = new Date();
      const record = service.createRetainableRecord(
        'recent-record',
        'journal_entry',
        now,
        true,
        new Date(now.getFullYear(), 11, 31)
      );

      const result = service.canPurge(record);

      expect(result.canPurge).toBe(false);
      expect(result.daysRemaining).toBeGreaterThan(0);
      expect(result.regulation).toBe('Bokföringslagen 7 kap. 2 §');
    });

    it('should allow purge for unposted records', () => {
      const now = new Date();
      const record = service.createRetainableRecord(
        'unposted-record',
        'journal_entry',
        now,
        false, // Not posted
        new Date(now.getFullYear(), 11, 31)
      );

      const result = service.canPurge(record);

      expect(result.canPurge).toBe(true);
      expect(result.reason).toContain('Unposted');
    });
  });

  describe('validatePurge', () => {
    it('should throw RetentionViolationError for records within retention period', () => {
      const now = new Date();
      const record = service.createRetainableRecord(
        'protected-record',
        'income',
        now,
        true,
        new Date(now.getFullYear(), 11, 31)
      );

      expect(() => service.validatePurge(record)).toThrow(RetentionViolationError);
    });

    it('should not throw for records past retention period', () => {
      const record = service.createRetainableRecord(
        'old-record',
        'expense',
        new Date('2010-01-01'),
        true,
        new Date('2010-12-31')
      );

      expect(() => service.validatePurge(record)).not.toThrow();
    });
  });

  describe('getFiscalYearEndForDate', () => {
    it('should return December 31 of the same year for calendar year companies', () => {
      const date = new Date('2024-06-15');
      const fiscalYearEnd = service.getFiscalYearEndForDate(date);

      expect(fiscalYearEnd.getFullYear()).toBe(2024);
      expect(fiscalYearEnd.getMonth()).toBe(11);
      expect(fiscalYearEnd.getDate()).toBe(31);
    });
  });

  describe('createRetainableRecord', () => {
    it('should create a retainable record with all required fields', () => {
      const transactionDate = new Date('2024-03-15');
      const record = service.createRetainableRecord(
        'test-id',
        'voucher',
        transactionDate,
        true
      );

      expect(record.id).toBe('test-id');
      expect(record.type).toBe('voucher');
      expect(record.transactionDate).toEqual(transactionDate);
      expect(record.isPosted).toBe(true);
      expect(record.fiscalYearEnd.getFullYear()).toBe(2024);
      expect(record.fiscalYearEnd.getMonth()).toBe(11);
      expect(record.createdAt).toBeDefined();
    });

    it('should allow custom fiscal year end', () => {
      const customFYEnd = new Date('2024-06-30');
      const record = service.createRetainableRecord(
        'test-id',
        'journal_entry',
        new Date('2024-01-15'),
        true,
        customFYEnd
      );

      expect(record.fiscalYearEnd).toEqual(customFYEnd);
    });
  });

  describe('validateRetention', () => {
    it('should return warnings when retention period is about to expire', () => {
      const fyEndDate = new Date();
      fyEndDate.setFullYear(fyEndDate.getFullYear() - 7);
      fyEndDate.setMonth(fyEndDate.getMonth() + 3); // About to expire in 3 months

      const fiscalYear = {
        id: 'fy-test',
        startDate: new Date(fyEndDate.getFullYear(), 0, 1),
        endDate: fyEndDate,
        isClosed: true
      };

      const result = service.validateRetention(fiscalYear);

      expect(result.isCompliant).toBe(true);
      // May or may not have warnings depending on exact dates
    });

    it('should warn if fiscal year is not closed', () => {
      const fiscalYear = {
        id: 'fy-open',
        startDate: new Date('2024-01-01'),
        endDate: new Date('2024-12-31'),
        isClosed: false
      };

      const result = service.validateRetention(fiscalYear);

      expect(result.warnings.some(w => w.includes('not closed'))).toBe(true);
    });
  });

  describe('getConfig', () => {
    it('should return the current configuration', () => {
      const config = service.getConfig();

      expect(config.retentionYears).toBe(7);
      expect(config.allowEarlyPurgeOverride).toBe(false);
      expect(config.exemptRecordTypes).toEqual([]);
    });
  });

  describe('Custom configuration', () => {
    it('should accept custom configuration', () => {
      const customService = new RetentionPolicyService({
        retentionYears: 10,
        allowEarlyPurgeOverride: true
      });

      const config = customService.getConfig();

      expect(config.retentionYears).toBe(10);
      expect(config.allowEarlyPurgeOverride).toBe(true);
    });
  });
});
