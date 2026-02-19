// Fiscal Year Service Tests
import { describe, it, expect, beforeEach } from 'vitest';
import { FiscalYearService } from './fiscal-year-service.js';
import { FiscalYearError } from '../../compliance/errors/ComplianceErrors.js';
import { CLOSING_ACCOUNTS } from '../types/fiscal-year.js';

describe('FiscalYearService', () => {
  let service: FiscalYearService;

  beforeEach(() => {
    service = new FiscalYearService();
  });

  describe('CLOSING_ACCOUNTS constants', () => {
    it('should have correct BAS account numbers', () => {
      expect(CLOSING_ACCOUNTS.CURRENT_YEAR_RESULT).toBe(2099);
      expect(CLOSING_ACCOUNTS.RETAINED_EARNINGS).toBe(2091);
      expect(CLOSING_ACCOUNTS.SHARE_CAPITAL).toBe(2081);
    });
  });

  describe('createFiscalYear', () => {
    it('should create a fiscal year with correct dates', async () => {
      const fy = await service.createFiscalYear({
        startDate: new Date('2024-01-01'),
        endDate: new Date('2024-12-31')
      });

      expect(fy.id).toBeDefined();
      expect(fy.status).toBe('open');
      expect(fy.yearDesignation).toBe('2024');
      expect(fy.startDate.getFullYear()).toBe(2024);
      expect(fy.endDate.getFullYear()).toBe(2024);
      expect(fy.createdAt).toBeDefined();
    });

    it('should generate year designation for split fiscal years', async () => {
      const fy = await service.createFiscalYear({
        startDate: new Date('2024-07-01'),
        endDate: new Date('2025-06-30')
      });

      expect(fy.yearDesignation).toBe('2024/2025');
    });

    it('should throw error if end date is before start date', async () => {
      await expect(
        service.createFiscalYear({
          startDate: new Date('2024-12-31'),
          endDate: new Date('2024-01-01')
        })
      ).rejects.toThrow(FiscalYearError);
    });

    it('should throw error if fiscal years overlap', async () => {
      await service.createFiscalYear({
        startDate: new Date('2024-01-01'),
        endDate: new Date('2024-12-31')
      });

      await expect(
        service.createFiscalYear({
          startDate: new Date('2024-06-01'),
          endDate: new Date('2025-05-31')
        })
      ).rejects.toThrow(FiscalYearError);
    });

    it('should allow custom year designation', async () => {
      const fy = await service.createFiscalYear({
        startDate: new Date('2024-01-01'),
        endDate: new Date('2024-12-31'),
        yearDesignation: 'FY2024'
      });

      expect(fy.yearDesignation).toBe('FY2024');
    });

    it('should set companyId if provided', async () => {
      const fy = await service.createFiscalYear({
        startDate: new Date('2024-01-01'),
        endDate: new Date('2024-12-31'),
        companyId: 'company-123'
      });

      expect(fy.companyId).toBe('company-123');
    });
  });

  describe('getFiscalYear', () => {
    it('should return fiscal year by ID', async () => {
      const created = await service.createFiscalYear({
        startDate: new Date('2024-01-01'),
        endDate: new Date('2024-12-31')
      });

      const retrieved = await service.getFiscalYear(created.id);

      expect(retrieved).toBeDefined();
      expect(retrieved?.id).toBe(created.id);
    });

    it('should return null for non-existent ID', async () => {
      const result = await service.getFiscalYear('non-existent');
      expect(result).toBeNull();
    });
  });

  describe('getAllFiscalYears', () => {
    it('should return all fiscal years sorted by start date descending', async () => {
      await service.createFiscalYear({
        startDate: new Date('2022-01-01'),
        endDate: new Date('2022-12-31')
      });
      await service.createFiscalYear({
        startDate: new Date('2024-01-01'),
        endDate: new Date('2024-12-31')
      });
      await service.createFiscalYear({
        startDate: new Date('2023-01-01'),
        endDate: new Date('2023-12-31')
      });

      const allFYs = await service.getAllFiscalYears();

      expect(allFYs).toHaveLength(3);
      expect(allFYs[0]?.yearDesignation).toBe('2024');
      expect(allFYs[1]?.yearDesignation).toBe('2023');
      expect(allFYs[2]?.yearDesignation).toBe('2022');
    });
  });

  describe('getFiscalYearForDate', () => {
    it('should return the correct fiscal year for a given date', async () => {
      await service.createFiscalYear({
        startDate: new Date('2024-01-01'),
        endDate: new Date('2024-12-31')
      });

      const fy = await service.getFiscalYearForDate(new Date('2024-06-15'));

      expect(fy).toBeDefined();
      expect(fy?.yearDesignation).toBe('2024');
    });

    it('should return null if no fiscal year contains the date', async () => {
      await service.createFiscalYear({
        startDate: new Date('2024-01-01'),
        endDate: new Date('2024-12-31')
      });

      const fy = await service.getFiscalYearForDate(new Date('2023-06-15'));

      expect(fy).toBeNull();
    });
  });

  describe('getOpenFiscalYears', () => {
    it('should return only open fiscal years', async () => {
      await service.createFiscalYear({
        startDate: new Date('2024-01-01'),
        endDate: new Date('2024-12-31')
      });
      await service.createFiscalYear({
        startDate: new Date('2025-01-01'),
        endDate: new Date('2025-12-31')
      });

      const openFYs = await service.getOpenFiscalYears();

      expect(openFYs).toHaveLength(2);
      expect(openFYs.every(fy => fy.status === 'open')).toBe(true);
    });
  });

  describe('generateClosingEntries', () => {
    it('should throw error for non-existent fiscal year', async () => {
      await expect(
        service.generateClosingEntries('non-existent')
      ).rejects.toThrow(FiscalYearError);
    });

    it('should throw error for non-open fiscal year', async () => {
      const fy = await service.createFiscalYear({
        startDate: new Date('2024-01-01'),
        endDate: new Date('2024-12-31')
      });

      // Manually set status to closed for this test
      (fy as any).status = 'closed';

      await expect(
        service.generateClosingEntries(fy.id)
      ).rejects.toThrow(FiscalYearError);
    });
  });

  describe('closeFiscalYear', () => {
    it('should throw error for non-existent fiscal year', async () => {
      await expect(
        service.closeFiscalYear('non-existent', 'admin')
      ).rejects.toThrow(FiscalYearError);
    });
  });
});
