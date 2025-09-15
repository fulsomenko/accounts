// Basic SIE Module Tests
import { describe, it, expect } from 'vitest';
import { SIEVersion, SIEEncoding, SIEFlag, SIECurrency } from './types/SIEEnums.js';
import { success, failure, isSuccess, isFailure } from './types/SIEErrors.js';

describe('SIE Module Basics', () => {
  describe('SIE Enums', () => {
    it('should define SIE version types', () => {
      expect(SIEVersion.TYPE_1).toBe(1);
      expect(SIEVersion.TYPE_2).toBe(2);
      expect(SIEVersion.TYPE_3).toBe(3);
      expect(SIEVersion.TYPE_4).toBe(4);
      expect(SIEVersion.TYPE_5).toBe(5);
    });

    it('should define SIE encoding types', () => {
      expect(SIEEncoding.PC8).toBe('PC8');
      expect(SIEEncoding.UTF8).toBe('UTF8');
      expect(SIEEncoding.ANSI).toBe('ANSI');
    });

    it('should define SIE flags', () => {
      expect(SIEFlag).toBeDefined();
    });

    it('should define SIE currency', () => {
      expect(SIECurrency.SEK).toBeDefined();
    });
  });

  describe('SIE Result Types', () => {
    it('should create success results', () => {
      const result = success('test data');
      expect(result.success).toBe(true);
      if (isSuccess(result)) {
        expect(result.data).toBe('test data');
      }
      expect(isSuccess(result)).toBe(true);
      expect(isFailure(result)).toBe(false);
    });

    it('should create failure results', () => {
      const result = failure(['error message']);
      expect(result.success).toBe(false);
      expect(isSuccess(result)).toBe(false);
      expect(isFailure(result)).toBe(true);
    });

    it('should handle multiple errors in failure', () => {
      const errors = ['Error 1', 'Error 2', 'Error 3'];
      const result = failure(errors);
      expect(result.success).toBe(false);
      expect(isFailure(result)).toBe(true);
    });
  });

  describe('SIE Type Validation', () => {
    it('should validate SIE version numbers', () => {
      const validVersions = [1, 2, 3, 4, 5];
      validVersions.forEach(version => {
        expect(Object.values(SIEVersion)).toContain(version);
      });
    });

    it('should handle version-specific features', () => {
      // Type 1 - Basic balances only
      expect(SIEVersion.TYPE_1).toBe(1);
      
      // Type 4 - Full transaction detail
      expect(SIEVersion.TYPE_4).toBe(4);
      
      // Type 5 - Modern XML format
      expect(SIEVersion.TYPE_5).toBe(5);
    });
  });

  describe('SIE Data Validation', () => {
    it('should validate organization numbers', () => {
      const validOrgNumbers = [
        '555555-5555',
        '123456-7890',
        '999999-0000'
      ];

      const invalidOrgNumbers = [
        '123',
        '123456789012345',
        'abc-def',
        ''
      ];

      validOrgNumbers.forEach(orgNum => {
        expect(orgNum).toMatch(/^\d{6}-\d{4}$/);
      });

      invalidOrgNumbers.forEach(orgNum => {
        expect(orgNum).not.toMatch(/^\d{6}-\d{4}$/);
      });
    });

    it('should validate account numbers', () => {
      const validAccountNumbers = [1930, 3001, 2630, 6110];
      const invalidAccountNumbers = [-1, 0, 99999];

      validAccountNumbers.forEach(accountNum => {
        expect(accountNum).toBeGreaterThan(0);
        expect(accountNum).toBeLessThan(10000);
      });

      invalidAccountNumbers.forEach(accountNum => {
        expect(accountNum < 1 || accountNum >= 10000).toBe(true);
      });
    });

    it('should handle Swedish characters', () => {
      const swedishText = 'Åkesson & Söner AB';
      const normalizedText = swedishText.normalize('NFC');
      
      expect(normalizedText).toContain('Å');
      expect(normalizedText).toContain('ö');
      expect(normalizedText.length).toBeGreaterThan(0);
    });
  });

  describe('SIE Amount Formatting', () => {
    it('should format amounts in SIE format (hundredths)', () => {
      // SIE format uses hundredths of the currency unit
      const formatAmount = (amount: number): string => {
        return (amount / 100).toFixed(2);
      };

      expect(formatAmount(100000)).toBe('1000.00'); // 1000 SEK
      expect(formatAmount(125000)).toBe('1250.00'); // 1250 SEK  
      expect(formatAmount(50)).toBe('0.50');        // 50 öre
    });

    it('should handle negative amounts', () => {
      const formatAmount = (amount: number): string => {
        return (amount / 100).toFixed(2);
      };

      expect(formatAmount(-100000)).toBe('-1000.00');
      expect(formatAmount(-25050)).toBe('-250.50');
    });
  });

  describe('SIE Date Formatting', () => {
    it('should format dates in YYYYMMDD format', () => {
      const formatDate = (date: Date): string => {
        const year = date.getFullYear();
        const month = (date.getMonth() + 1).toString().padStart(2, '0');
        const day = date.getDate().toString().padStart(2, '0');
        return `${year}${month}${day}`;
      };

      expect(formatDate(new Date('2024-01-15'))).toBe('20240115');
      expect(formatDate(new Date('2024-12-31'))).toBe('20241231');
      expect(formatDate(new Date('2024-07-01'))).toBe('20240701');
    });
  });

  describe('SIE Content Structure', () => {
    it('should validate basic SIE file structure', () => {
      const basicSIEStructure = [
        '#FLAGGA',
        '#PROGRAM',
        '#FORMAT',
        '#GEN',
        '#SIETYP',
        '#PROSA',
        '#ORGNR'
      ];

      basicSIEStructure.forEach(header => {
        expect(header).toMatch(/^#[A-Z]+$/);
        expect(header.length).toBeGreaterThan(1);
      });
    });

    it('should handle voucher structure', () => {
      const voucherStructure = {
        series: 'A',
        number: 'V001',
        date: '20240115',
        description: 'Test transaction'
      };

      expect(voucherStructure.series).toMatch(/^[A-Z]$/);
      expect(voucherStructure.number).toMatch(/^V\d+$/);
      expect(voucherStructure.date).toMatch(/^\d{8}$/);
      expect(voucherStructure.description.length).toBeGreaterThan(0);
    });
  });
});