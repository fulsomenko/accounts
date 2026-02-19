// Period Lock Service Tests
import { describe, it, expect, beforeEach } from 'vitest';
import { PeriodLockService } from './period-lock-service.js';
import { PeriodLockError } from '../../compliance/errors/ComplianceErrors.js';

describe('PeriodLockService', () => {
  let service: PeriodLockService;

  beforeEach(() => {
    service = new PeriodLockService();
  });

  describe('lockPeriod', () => {
    it('should lock a period successfully', async () => {
      const lock = await service.lockPeriod({
        period: { year: 2024, month: 1 },
        lockedBy: 'admin'
      });

      expect(lock.id).toBeDefined();
      expect(lock.status).toBe('locked');
      expect(lock.period.year).toBe(2024);
      expect(lock.period.month).toBe(1);
      expect(lock.lockedBy).toBe('admin');
      expect(lock.lockedAt).toBeDefined();
    });

    it('should throw error if period is already locked', async () => {
      await service.lockPeriod({
        period: { year: 2024, month: 1 },
        lockedBy: 'admin'
      });

      await expect(
        service.lockPeriod({
          period: { year: 2024, month: 1 },
          lockedBy: 'other-admin'
        })
      ).rejects.toThrow(PeriodLockError);
    });

    it('should include notes if provided', async () => {
      const lock = await service.lockPeriod({
        period: { year: 2024, month: 1 },
        lockedBy: 'admin',
        notes: 'Monthly closing'
      });

      expect(lock.notes).toBe('Monthly closing');
    });
  });

  describe('unlockPeriod', () => {
    it('should unlock a period with reason', async () => {
      const lock = await service.lockPeriod({
        period: { year: 2024, month: 1 },
        lockedBy: 'admin'
      });

      const unlocked = await service.unlockPeriod({
        lockId: lock.id,
        unlockedBy: 'supervisor',
        reason: 'Need to make correction'
      });

      expect(unlocked.status).toBe('unlocked');
      expect(unlocked.unlockedBy).toBe('supervisor');
      expect(unlocked.unlockReason).toBe('Need to make correction');
      expect(unlocked.unlockedAt).toBeDefined();
    });

    it('should throw error if lock does not exist', async () => {
      await expect(
        service.unlockPeriod({
          lockId: 'non-existent',
          unlockedBy: 'admin',
          reason: 'test'
        })
      ).rejects.toThrow('Period lock not found');
    });

    it('should throw error if reason is not provided', async () => {
      const lock = await service.lockPeriod({
        period: { year: 2024, month: 1 },
        lockedBy: 'admin'
      });

      await expect(
        service.unlockPeriod({
          lockId: lock.id,
          unlockedBy: 'admin',
          reason: ''
        })
      ).rejects.toThrow('reason is required');
    });

    it('should throw error if period is not currently locked', async () => {
      const lock = await service.lockPeriod({
        period: { year: 2024, month: 1 },
        lockedBy: 'admin'
      });

      await service.unlockPeriod({
        lockId: lock.id,
        unlockedBy: 'admin',
        reason: 'First unlock'
      });

      await expect(
        service.unlockPeriod({
          lockId: lock.id,
          unlockedBy: 'admin',
          reason: 'Second unlock'
        })
      ).rejects.toThrow('not currently locked');
    });
  });

  describe('isLocked', () => {
    it('should return true for locked period', async () => {
      await service.lockPeriod({
        period: { year: 2024, month: 1 },
        lockedBy: 'admin'
      });

      const isLocked = await service.isLocked(new Date('2024-01-15'));

      expect(isLocked).toBe(true);
    });

    it('should return false for unlocked period', async () => {
      const isLocked = await service.isLocked(new Date('2024-06-15'));

      expect(isLocked).toBe(false);
    });
  });

  describe('validateDate', () => {
    it('should return lock information for locked period', async () => {
      const lock = await service.lockPeriod({
        period: { year: 2024, month: 1 },
        lockedBy: 'admin'
      });

      const result = await service.validateDate(new Date('2024-01-15'));

      expect(result.isLocked).toBe(true);
      expect(result.lock).toBeDefined();
      expect(result.lock?.id).toBe(lock.id);
      expect(result.message).toContain('locked');
    });

    it('should return open status for unlocked period', async () => {
      const result = await service.validateDate(new Date('2024-06-15'));

      expect(result.isLocked).toBe(false);
      expect(result.lock).toBeUndefined();
      expect(result.message).toContain('open');
    });
  });

  describe('validateOperation', () => {
    it('should throw PeriodLockError for locked period', async () => {
      await service.lockPeriod({
        period: { year: 2024, month: 1 },
        lockedBy: 'admin'
      });

      await expect(
        service.validateOperation(new Date('2024-01-15'), 'create journal entry')
      ).rejects.toThrow(PeriodLockError);
    });

    it('should not throw for unlocked period', async () => {
      await expect(
        service.validateOperation(new Date('2024-06-15'), 'create journal entry')
      ).resolves.not.toThrow();
    });
  });

  describe('getLockedPeriods', () => {
    it('should return all locked periods sorted by date', async () => {
      await service.lockPeriod({
        period: { year: 2024, month: 3 },
        lockedBy: 'admin'
      });
      await service.lockPeriod({
        period: { year: 2024, month: 1 },
        lockedBy: 'admin'
      });
      await service.lockPeriod({
        period: { year: 2024, month: 2 },
        lockedBy: 'admin'
      });

      const lockedPeriods = await service.getLockedPeriods();

      expect(lockedPeriods).toHaveLength(3);
      expect(lockedPeriods[0]?.period.month).toBe(1);
      expect(lockedPeriods[1]?.period.month).toBe(2);
      expect(lockedPeriods[2]?.period.month).toBe(3);
    });
  });

  describe('lockPeriodsUpTo', () => {
    it('should lock all periods up to specified period', async () => {
      const locked = await service.lockPeriodsUpTo(
        { year: 2024, month: 3 },
        'admin'
      );

      expect(locked).toHaveLength(3);
      expect(locked[0]?.period.month).toBe(1);
      expect(locked[1]?.period.month).toBe(2);
      expect(locked[2]?.period.month).toBe(3);
    });

    it('should skip already locked periods', async () => {
      await service.lockPeriod({
        period: { year: 2024, month: 1 },
        lockedBy: 'admin'
      });

      const locked = await service.lockPeriodsUpTo(
        { year: 2024, month: 3 },
        'admin'
      );

      expect(locked).toHaveLength(2); // Only months 2 and 3
    });
  });

  describe('getAuditLog', () => {
    it('should record lock and unlock actions', async () => {
      const lock = await service.lockPeriod({
        period: { year: 2024, month: 1 },
        lockedBy: 'admin'
      });

      await service.unlockPeriod({
        lockId: lock.id,
        unlockedBy: 'supervisor',
        reason: 'Correction needed'
      });

      const auditLog = service.getAuditLog();

      expect(auditLog).toHaveLength(2);
      expect(auditLog[0]?.action).toBe('lock');
      expect(auditLog[1]?.action).toBe('unlock');
      expect(auditLog[1]?.reason).toBe('Correction needed');
    });

    it('should filter by period', async () => {
      await service.lockPeriod({
        period: { year: 2024, month: 1 },
        lockedBy: 'admin'
      });
      await service.lockPeriod({
        period: { year: 2024, month: 2 },
        lockedBy: 'admin'
      });

      const auditLog = service.getAuditLog({ year: 2024, month: 1 });

      expect(auditLog).toHaveLength(1);
      expect(auditLog[0]?.period.month).toBe(1);
    });
  });

  describe('formatPeriod', () => {
    it('should format period as YYYY-MM', () => {
      const formatted = service.formatPeriod({ year: 2024, month: 1 });
      expect(formatted).toBe('2024-01');
    });

    it('should pad single digit months', () => {
      const formatted = service.formatPeriod({ year: 2024, month: 9 });
      expect(formatted).toBe('2024-09');
    });
  });

  describe('parsePeriod', () => {
    it('should parse YYYY-MM format', () => {
      const period = service.parsePeriod('2024-03');

      expect(period.year).toBe(2024);
      expect(period.month).toBe(3);
    });

    it('should throw error for invalid format', () => {
      expect(() => service.parsePeriod('invalid')).toThrow('Invalid period string');
    });

    it('should throw error for invalid month', () => {
      expect(() => service.parsePeriod('2024-13')).toThrow('Invalid period string');
    });
  });
});
