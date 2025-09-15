// SIE Formatters Tests
import { describe, it, expect, beforeEach } from 'vitest';
import { SIE1Formatter } from './SIE1Formatter.js';
import { SIE2Formatter } from './SIE2Formatter.js';
import { SIE3Formatter } from './SIE3Formatter.js';
import { SIE4Formatter } from './SIE4Formatter.js';
import { SIEVersion, SIEEncoding, SIEFlag, AccountType, SIECurrency, ChartType, VOUCHER_SERIES } from '../types/SIEEnums.js';
import type { SIEData, SIECompanyInfo, SIEAccount, SIEAddress, SIEFiscalYear } from '../types/SIETypes.js';
import { OrganizationNumber, AccountNumber, SIEAmount, VoucherNumber } from '../types/SIEBrandedTypes.js';

// Mock SIE data for testing
const mockCompanyInfo: SIECompanyInfo = {
  organizationNumber: OrganizationNumber('555555-5555'),
  name: 'Test Company AB',
  address: {
    street: 'Test Street 123',
    postalCode: '12345',
    city: 'Stockholm',
    phone: '08-123 456 78'
  } as SIEAddress,
  fiscalYears: [{
    id: 2024,
    startDate: new Date('2024-01-01'),
    endDate: new Date('2024-12-31')
  } as SIEFiscalYear],
  currency: SIECurrency.SEK,
  chartType: ChartType.BAS2007
};

const mockAccounts: SIEAccount[] = [
  {
    number: AccountNumber(1510),
    name: 'Kundfordringar',
    type: AccountType.ASSET,
    openingBalance: SIEAmount(0),
    closingBalance: SIEAmount(1000)
  },
  {
    number: AccountNumber(3001),
    name: 'Försäljning varor, Sverige', 
    type: AccountType.REVENUE,
    openingBalance: SIEAmount(0),
    closingBalance: SIEAmount(-2000)
  }
];

const baseSIEData: SIEData = {
  version: SIEVersion.TYPE_4,
  encoding: SIEEncoding.PC8,
  flag: SIEFlag.NORMAL,
  generatedDate: new Date('2024-01-15T10:30:00.000Z'),
  generatedBy: 'test-user',
  program: 'Test Program',
  programVersion: '1.0.0',
  companyInfo: mockCompanyInfo,
  accounts: mockAccounts,
  vouchers: []
};

describe('SIE Formatters', () => {
  describe('SIE1Formatter', () => {
    let formatter: SIE1Formatter;

    beforeEach(() => {
      formatter = new SIE1Formatter();
    });

    it('should initialize with correct version', () => {
      expect(formatter.getVersion()).toBe(SIEVersion.TYPE_1);
    });

    it('should support TYPE_1 features', () => {
      const features = formatter.getSupportedFeatures();
      expect(features.supportsTransactions).toBe(false);
      expect(features.supportsDimensions).toBe(false);
      expect(features.supportsBalances).toBe(true);
    });

    it('should format basic SIE1 header', () => {
      const sie1Data = { ...baseSIEData, version: SIEVersion.TYPE_1 };
      const header = formatter.formatHeader(sie1Data);
      
      expect(header).toContain('#FLAGGA 0');
      expect(header).toContain('#FORMAT PC8');
      expect(header).toContain('#SIETYP 1');
      expect(header).toContain('#PROGRAM "Test Program" 1.0.0');
      expect(header).toContain('#GEN 20240115 test-user');
    });

    it('should format company information', () => {
      const sie1Data = { ...baseSIEData, version: SIEVersion.TYPE_1 };
      const companySection = formatter.formatCompany(sie1Data);
      
      expect(companySection).toContain('#ORGNR 555555-5555');
      expect(companySection).toContain('#FNAMN "Test Company AB"');
      expect(companySection).toContain('#ADRESS "Test Street 123" "12345" "Stockholm" "08-123 456 78"');
    });

    it('should format chart of accounts', () => {
      const sie1Data = { ...baseSIEData, version: SIEVersion.TYPE_1 };
      const accountSection = formatter.formatAccounts(sie1Data.accounts);
      
      expect(accountSection).toContain('#KONTO 1510 "Kundfordringar"');
      expect(accountSection).toContain('#KONTO 3001 "Försäljning varor, Sverige"');
    });

    it('should format account balances for TYPE_1', () => {
      const sie1Data = { ...baseSIEData, version: SIEVersion.TYPE_1 };
      const balanceSection = formatter.formatBalances(sie1Data);
      
      // SIE1 should include balance information
      expect(balanceSection).toContain('1510');
      expect(balanceSection).toContain('3001');
    });

    it('should not include transactions in SIE1 format', () => {
      const sie1Data = { 
        ...baseSIEData, 
        version: SIEVersion.TYPE_1,
        vouchers: [{
          series: VOUCHER_SERIES.MANUAL,
          number: VoucherNumber(1), 
          date: new Date('2024-01-15'),
          description: 'Test transaction',
          transactions: [{
            account: AccountNumber(1510),
            amount: SIEAmount(1000),
            debit: SIEAmount(1000),
            credit: SIEAmount(0),
            description: 'Test'
          }]
        }]
      };
      
      const result = formatter.format(sie1Data);
      
      // Should not contain transaction markers
      expect(result).not.toContain('#VER');
      expect(result).not.toContain('#TRANS');
    });

    it('should create complete SIE1 format', () => {
      const sie1Data = { ...baseSIEData, version: SIEVersion.TYPE_1 };
      const result = formatter.format(sie1Data);
      
      // Check basic structure
      expect(result).toContain('#FLAGGA 0');
      expect(result).toContain('#SIETYP 1');
      expect(result).toContain('#ORGNR');
      expect(result).toContain('#KONTO');
      
      // Should be proper SIE format (line-based)
      const lines = result.split('\n');
      expect(lines.length).toBeGreaterThan(5);
    });
  });

  describe('SIE2Formatter', () => {
    let formatter: SIE2Formatter;

    beforeEach(() => {
      formatter = new SIE2Formatter();
    });

    it('should initialize with correct version', () => {
      expect(formatter.getVersion()).toBe(SIEVersion.TYPE_2);
    });

    it('should support TYPE_2 features', () => {
      const features = formatter.getSupportedFeatures();
      expect(features.supportsTransactions).toBe(true);
      expect(features.supportsDimensions).toBe(false);
      expect(features.supportsBalances).toBe(true);
    });

    it('should format SIE2 header correctly', () => {
      const sie2Data = { ...baseSIEData, version: SIEVersion.TYPE_2 };
      const header = formatter.formatHeader(sie2Data);
      
      expect(header).toContain('#FLAGGA 0');
      expect(header).toContain('#FORMAT PC8');
      expect(header).toContain('#SIETYP 2');
    });

    it('should create complete SIE2 format', () => {
      const sie2Data = { ...baseSIEData, version: SIEVersion.TYPE_2 };
      const result = formatter.format(sie2Data);
      
      expect(result).toContain('#SIETYP 2');
      expect(result).toContain('#KONTO');
      expect(result).toContain('#KTYP');
    });
  });

  describe('SIE3Formatter', () => {
    let formatter: SIE3Formatter;

    beforeEach(() => {
      formatter = new SIE3Formatter();
    });

    it('should initialize with correct version', () => {
      expect(formatter.getVersion()).toBe(SIEVersion.TYPE_3);
    });

    it('should support TYPE_3 features', () => {
      const features = formatter.getSupportedFeatures();
      expect(features.supportsTransactions).toBe(true);
      expect(features.supportsDimensions).toBe(true);
      expect(features.supportsBalances).toBe(true);
    });

    it('should format SIE3 header correctly', () => {
      const sie3Data = { ...baseSIEData, version: SIEVersion.TYPE_3 };
      const header = formatter.formatHeader(sie3Data);
      
      expect(header).toContain('#FLAGGA 0');
      expect(header).toContain('#FORMAT PC8');
      expect(header).toContain('#SIETYP 3');
    });

    it('should create complete SIE3 format', () => {
      const sie3Data = { ...baseSIEData, version: SIEVersion.TYPE_3 };
      const result = formatter.format(sie3Data);
      
      expect(result).toContain('#SIETYP 3');
      expect(result).toContain('#KONTO');
      expect(result).toContain('#KTYP');
    });
  });

  describe('SIE4Formatter', () => {
    let formatter: SIE4Formatter;

    beforeEach(() => {
      formatter = new SIE4Formatter();
    });

    it('should initialize with correct version', () => {
      expect(formatter.getVersion()).toBe(SIEVersion.TYPE_4);
    });

    it('should support TYPE_4 features', () => {
      const features = formatter.getSupportedFeatures();
      expect(features.supportsTransactions).toBe(true);
      expect(features.supportsDimensions).toBe(true);
      expect(features.supportsBalances).toBe(true);
    });

    it('should format SIE4 header correctly', () => {
      const header = formatter.formatHeader(baseSIEData);
      
      expect(header).toContain('#FLAGGA 0');
      expect(header).toContain('#FORMAT PC8');
      expect(header).toContain('#SIETYP 4');
      expect(header).toContain('#PROGRAM "Test Program" 1.0.0');
      expect(header).toContain('#GEN 20240115 test-user');
    });

    it('should format transactions in SIE4', () => {
      const sie4Data = { 
        ...baseSIEData,
        vouchers: [{
          series: VOUCHER_SERIES.MANUAL,
          number: VoucherNumber(1),
          date: new Date('2024-01-15'),
          description: 'Test transaction',
          transactions: [
            {
              account: AccountNumber(1510),
              amount: SIEAmount(1000),
              debit: SIEAmount(1000),
              credit: SIEAmount(0),
              description: 'Customer receivable'
            },
            {
              account: AccountNumber(3001),
              amount: SIEAmount(-1000),
              debit: SIEAmount(0),
              credit: SIEAmount(1000),
              description: 'Sales revenue'
            }
          ]
        }]
      };
      
      const transactionSection = formatter.formatTransactions(sie4Data);
      
      expect(transactionSection).toContain('#VER');
      expect(transactionSection).toContain('A 1 20240115');
      expect(transactionSection).toContain('#TRANS 1510');
      expect(transactionSection).toContain('#TRANS 3001');
    });

    it('should create complete SIE4 format with transactions', () => {
      const sie4Data = { 
        ...baseSIEData,
        vouchers: [{
          series: VOUCHER_SERIES.MANUAL,
          number: VoucherNumber(1),
          date: new Date('2024-01-15'),
          description: 'Test transaction',
          transactions: [
            {
              account: AccountNumber(1510),
              amount: SIEAmount(1000),
              debit: SIEAmount(1000),
              credit: SIEAmount(0),
              description: 'Debit entry'
            },
            {
              account: AccountNumber(3001),
              amount: SIEAmount(-1000),
              debit: SIEAmount(0),
              credit: SIEAmount(1000),
              description: 'Credit entry'
            }
          ]
        }]
      };
      
      const result = formatter.format(sie4Data);
      
      // Should contain all SIE4 sections
      expect(result).toContain('#FLAGGA 0');
      expect(result).toContain('#SIETYP 4');
      expect(result).toContain('#ORGNR');
      expect(result).toContain('#KONTO');
      expect(result).toContain('#VER');
      expect(result).toContain('#TRANS');
      
      // Should be well-structured
      const lines = result.split('\n');
      expect(lines.length).toBeGreaterThan(10);
    });

    it('should handle empty vouchers gracefully', () => {
      const result = formatter.format(baseSIEData);
      
      // Should still produce valid SIE4 format without transactions
      expect(result).toContain('#SIETYP 4');
      expect(result).toContain('#ORGNR');
      expect(result).toContain('#KONTO');
      expect(result).not.toContain('#VER');
    });
  });

  describe('Formatter Comparison', () => {
    it('should produce different output for SIE1 vs SIE4', () => {
      const sie1Formatter = new SIE1Formatter();
      const sie4Formatter = new SIE4Formatter();
      
      const sie1Data = { ...baseSIEData, version: SIEVersion.TYPE_1 };
      const sie4Data = { ...baseSIEData, version: SIEVersion.TYPE_4 };
      
      const sie1Output = sie1Formatter.format(sie1Data);
      const sie4Output = sie4Formatter.format(sie4Data);
      
      // Should have different SIETYP declarations
      expect(sie1Output).toContain('#SIETYP 1');
      expect(sie4Output).toContain('#SIETYP 4');
      
      // Both should have basic structure but different capabilities
      expect(sie1Output).toContain('#ORGNR');
      expect(sie4Output).toContain('#ORGNR');
      
      // SIE1 and SIE4 should be different (but not necessarily longer/shorter)
      expect(sie1Output).not.toBe(sie4Output);
    });

    it('should handle similar company data consistently', () => {
      const sie1Formatter = new SIE1Formatter();
      const sie4Formatter = new SIE4Formatter();
      
      const sie1Data = { ...baseSIEData, version: SIEVersion.TYPE_1 };
      const sie4Data = { ...baseSIEData, version: SIEVersion.TYPE_4 };
      
      const sie1Output = sie1Formatter.format(sie1Data);
      const sie4Output = sie4Formatter.format(sie4Data);
      
      // Both should contain same company info
      expect(sie1Output).toContain('555555-5555');
      expect(sie4Output).toContain('555555-5555');
      expect(sie1Output).toContain('Test Company AB');
      expect(sie4Output).toContain('Test Company AB');
    });
  });

  describe('Date Formatting', () => {
    it('should format dates consistently across formatters', () => {
      const sie1Formatter = new SIE1Formatter();
      const sie4Formatter = new SIE4Formatter();
      
      const testData = { 
        ...baseSIEData,
        generatedDate: new Date('2024-03-15T14:30:00.000Z')
      };
      
      const sie1Data = { ...testData, version: SIEVersion.TYPE_1 };
      const sie4Data = { ...testData, version: SIEVersion.TYPE_4 };
      
      const sie1Output = sie1Formatter.format(sie1Data);
      const sie4Output = sie4Formatter.format(sie4Data);
      
      // Both should contain the same formatted date
      expect(sie1Output).toContain('20240315');
      expect(sie4Output).toContain('20240315');
    });
  });
});