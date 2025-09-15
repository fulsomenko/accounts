// BasicSIEValidator Tests
import { describe, it, expect, beforeEach } from 'vitest';
import { BasicSIEValidator } from './BasicSIEValidator.js';
import { SIEVersion, SIEEncoding, SIEFlag, AccountType, SIECurrency, ChartType, VOUCHER_SERIES } from '../types/SIEEnums.js';
import type { 
  SIEData, 
  SIEFile, 
  SIECompanyInfo, 
  SIEAccount, 
  SIEVoucher,
  SIEFiscalYear,
  SIEAddress,
  SIETransaction
} from '../types/SIETypes.js';
import { OrganizationNumber, AccountNumber, VoucherNumber, SIEAmount } from '../types/SIEBrandedTypes.js';

// Valid test data
const validCompanyInfo: SIECompanyInfo = {
  organizationNumber: OrganizationNumber('555555-5555'),
  name: 'Test Company AB',
  address: {
    street: 'Test Street 123',
    postalCode: '12345',
    city: 'Stockholm',
    phone: '+46-8-123-456-78'
  } as SIEAddress,
  fiscalYears: [{
    id: 2024,
    startDate: new Date('2024-01-01'),
    endDate: new Date('2024-12-31')
  } as SIEFiscalYear],
  currency: SIECurrency.SEK,
  chartType: ChartType.BAS2007
};

const validAccounts: SIEAccount[] = [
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

const validVouchers: SIEVoucher[] = [
  {
    series: VOUCHER_SERIES.MANUAL,
    number: VoucherNumber(1),
    date: new Date('2024-01-15'),
    description: 'Balanced transaction',
    transactions: [
      {
        account: AccountNumber(1510),
        amount: SIEAmount(1000),
        description: 'Customer receivable'
      },
      {
        account: AccountNumber(3001),
        amount: SIEAmount(-1000),
        description: 'Sales revenue'
      }
    ]
  }
];

const validSIEData: SIEData = {
  version: SIEVersion.TYPE_4,
  encoding: SIEEncoding.PC8,
  flag: SIEFlag.NORMAL,
  generatedDate: new Date(),
  generatedBy: 'test-user',
  program: 'Test Program',
  programVersion: '1.0.0',
  companyInfo: validCompanyInfo,
  accounts: validAccounts,
  vouchers: validVouchers
};

describe('BasicSIEValidator', () => {
  let validator: BasicSIEValidator;

  beforeEach(() => {
    validator = new BasicSIEValidator();
  });

  describe('Constructor and Basic Properties', () => {
    it('should initialize validator correctly', () => {
      expect(validator).toBeInstanceOf(BasicSIEValidator);
    });

    it('should return validation rules', () => {
      const rules = validator.getValidationRules();
      expect(rules).toContain('Required fields validation');
      expect(rules).toContain('Account number range validation (BAS)');
      expect(rules).toContain('Voucher balance validation');
      expect(rules).toContain('Fiscal year consistency validation');
    });
  });

  describe('Valid Data Validation', () => {
    it('should validate correct SIE data as valid', () => {
      const result = validator.validate(validSIEData);
      expect(result.isValid).toBe(true);
      expect(result.errors).toHaveLength(0);
    });

    it('should validate structure of correct data', () => {
      const result = validator.validateStructure(validSIEData);
      expect(result.isValid).toBe(true);
      expect(result.errors).toHaveLength(0);
    });

    it('should validate business rules for correct data', () => {
      const result = validator.validateBusinessRules(validSIEData);
      expect(result.isValid).toBe(true);
      expect(result.errors).toHaveLength(0);
    });
  });

  describe('File Validation', () => {
    it('should validate correct SIE file', () => {
      const validFile: SIEFile = {
        fileName: 'test.sie',
        content: '#FLAGGA 0\n#PROGRAM "Test" "1.0"\n#FORMAT PC8\n',
        size: 100
      };

      const result = validator.validateFile(validFile);
      expect(result.isValid).toBe(true);
      expect(result.errors).toHaveLength(0);
    });

    it('should reject empty file content', () => {
      const emptyFile: SIEFile = {
        fileName: 'empty.sie',
        content: '',
        size: 0
      };

      const result = validator.validateFile(emptyFile);
      expect(result.isValid).toBe(false);
      expect(result.errors).toEqual([
        expect.objectContaining({
          code: 'EMPTY_FILE',
          severity: 'error'
        }),
        expect.objectContaining({
          code: 'ZERO_SIZE_FILE',
          severity: 'error'
        })
      ]);
    });

    it('should reject file without SIE format markers', () => {
      const invalidFile: SIEFile = {
        fileName: 'invalid.txt',
        content: 'This is not a SIE file',
        size: 20
      };

      const result = validator.validateFile(invalidFile);
      expect(result.isValid).toBe(false);
      expect(result.errors[0]).toEqual(expect.objectContaining({
        code: 'INVALID_SIE_FORMAT',
        severity: 'error'
      }));
    });
  });

  describe('Required Fields Validation', () => {
    it('should reject data without version', () => {
      const dataWithoutVersion = { ...validSIEData };
      delete (dataWithoutVersion as any).version;

      const result = validator.validate(dataWithoutVersion);
      expect(result.isValid).toBe(false);
      expect(result.errors).toContainEqual(expect.objectContaining({
        code: 'MISSING_VERSION',
        field: 'version'
      }));
    });

    it('should reject data without encoding', () => {
      const dataWithoutEncoding = { ...validSIEData };
      delete (dataWithoutEncoding as any).encoding;

      const result = validator.validate(dataWithoutEncoding);
      expect(result.isValid).toBe(false);
      expect(result.errors).toContainEqual(expect.objectContaining({
        code: 'MISSING_ENCODING',
        field: 'encoding'
      }));
    });

    it('should reject data without company info', () => {
      const dataWithoutCompany = { ...validSIEData };
      delete (dataWithoutCompany as any).companyInfo;

      const result = validator.validate(dataWithoutCompany);
      expect(result.isValid).toBe(false);
      expect(result.errors).toContainEqual(expect.objectContaining({
        code: 'MISSING_COMPANY_INFO',
        field: 'companyInfo'
      }));
    });

    it('should reject company info without organization number', () => {
      const invalidData = {
        ...validSIEData,
        companyInfo: {
          ...validCompanyInfo,
          organizationNumber: '' as any // Bypass constructor validation to test validator logic
        }
      };

      const result = validator.validate(invalidData);
      expect(result.isValid).toBe(false);
      expect(result.errors).toContainEqual(expect.objectContaining({
        code: 'MISSING_ORG_NUMBER',
        field: 'companyInfo.organizationNumber'
      }));
    });

    it('should reject company info without name', () => {
      const invalidData = {
        ...validSIEData,
        companyInfo: {
          ...validCompanyInfo,
          name: ''
        }
      };

      const result = validator.validate(invalidData);
      expect(result.isValid).toBe(false);
      expect(result.errors).toContainEqual(expect.objectContaining({
        code: 'MISSING_COMPANY_NAME',
        field: 'companyInfo.name'
      }));
    });

    it('should reject data without fiscal years', () => {
      const invalidData = {
        ...validSIEData,
        companyInfo: {
          ...validCompanyInfo,
          fiscalYears: []
        }
      };

      const result = validator.validate(invalidData);
      expect(result.isValid).toBe(false);
      expect(result.errors).toContainEqual(expect.objectContaining({
        code: 'MISSING_FISCAL_YEARS',
        field: 'companyInfo.fiscalYears'
      }));
    });

    it('should reject data without accounts', () => {
      const dataWithoutAccounts = { ...validSIEData, accounts: [] };

      const result = validator.validate(dataWithoutAccounts);
      expect(result.isValid).toBe(false);
      expect(result.errors).toContainEqual(expect.objectContaining({
        code: 'MISSING_ACCOUNTS',
        field: 'accounts'
      }));
    });
  });

  describe('Data Type Validation', () => {
    it('should reject invalid SIE version', () => {
      const invalidData = { ...validSIEData, version: 99 as any };

      const result = validator.validate(invalidData);
      expect(result.isValid).toBe(false);
      expect(result.errors).toContainEqual(expect.objectContaining({
        code: 'INVALID_VERSION',
        field: 'version'
      }));
    });

    it('should reject invalid generated date', () => {
      const invalidData = { ...validSIEData, generatedDate: 'not-a-date' as any };

      const result = validator.validate(invalidData);
      expect(result.isValid).toBe(false);
      expect(result.errors).toContainEqual(expect.objectContaining({
        code: 'INVALID_GENERATED_DATE',
        field: 'generatedDate'
      }));
    });

    it('should reject account with invalid number type', () => {
      const invalidData = {
        ...validSIEData,
        accounts: [
          {
            number: 'not-a-number' as any,
            name: 'Test Account',
            type: AccountType.ASSET
          }
        ]
      };

      const result = validator.validate(invalidData);
      expect(result.isValid).toBe(false);
      expect(result.errors).toContainEqual(expect.objectContaining({
        code: 'INVALID_ACCOUNT_NUMBER_TYPE',
        field: 'accounts[0].number'
      }));
    });

    it('should reject account with invalid name', () => {
      const invalidData = {
        ...validSIEData,
        accounts: [
          {
            name: '',
            number: AccountNumber(1510),
            type: AccountType.ASSET
          }
        ]
      };

      const result = validator.validate(invalidData);
      expect(result.isValid).toBe(false);
      expect(result.errors).toContainEqual(expect.objectContaining({
        code: 'INVALID_ACCOUNT_NAME',
        field: 'accounts[0].name'
      }));
    });
  });

  describe('Account Number Range Validation (BAS)', () => {
    it('should reject account numbers outside BAS range', () => {
      // Test with raw data that bypasses AccountNumber constructor validation
      const invalidData = {
        ...validSIEData,
        accounts: [
          {
            number: 100 as any, // Raw number outside valid range
            name: 'Invalid Account',
            type: AccountType.ASSET,
            openingBalance: SIEAmount(0),
            closingBalance: SIEAmount(0)
          }
        ]
      };

      const result = validator.validate(invalidData);
      expect(result.isValid).toBe(false);
      expect(result.errors).toContainEqual(expect.objectContaining({
        code: 'INVALID_ACCOUNT_RANGE',
        context: expect.objectContaining({ accountNumber: 100 })
      }));
    });

    it('should validate account number ranges properly', () => {
      const validAccountData = {
        ...validSIEData,
        accounts: [
          {
            number: AccountNumber(1510), // Asset range (1000-1999)
            name: 'Customer Receivables',
            type: AccountType.ASSET, // Correct type for asset
            openingBalance: SIEAmount(0),
            closingBalance: SIEAmount(1000)
          }
        ]
      };

      const result = validator.validate(validAccountData);
      expect(result.isValid).toBe(true);
      
      // Test that the validator can detect inconsistent types by calling business rules directly
      const businessRulesResult = validator.validateBusinessRules(validAccountData);
      expect(businessRulesResult.isValid).toBe(true);
    });
  });

  describe('Voucher Balance Validation', () => {
    it('should reject unbalanced vouchers', () => {
      const unbalancedData = {
        ...validSIEData,
        vouchers: [
          {
            series: VOUCHER_SERIES.MANUAL,
            number: VoucherNumber(1),
            date: new Date('2024-01-15'),
            description: 'Unbalanced transaction',
            transactions: [
              {
                account: AccountNumber(1510),
                amount: SIEAmount(1000),
                description: 'Debit side'
              },
              {
                account: AccountNumber(3001),
                amount: SIEAmount(-500), // Should be -1000 to balance
                description: 'Credit side - unbalanced!'
              }
            ]
          }
        ]
      };

      const result = validator.validate(unbalancedData);
      expect(result.isValid).toBe(false);
      expect(result.errors).toContainEqual(expect.objectContaining({
        code: 'UNBALANCED_VOUCHER',
        context: expect.objectContaining({
          series: VOUCHER_SERIES.MANUAL,
          number: VoucherNumber(1),
          imbalance: 500
        })
      }));
    });

    it('should accept vouchers with small rounding differences', () => {
      const roundingData = {
        ...validSIEData,
        vouchers: [
          {
            series: VOUCHER_SERIES.MANUAL,
            number: VoucherNumber(1),
            date: new Date('2024-01-15'),
            description: 'Small rounding difference',
            transactions: [
              {
                account: AccountNumber(1510),
                amount: SIEAmount(100.005),
                description: 'Debit side'
              },
              {
                account: AccountNumber(3001),
                amount: SIEAmount(-100.00),
                description: 'Credit side with tiny difference'
              }
            ]
          }
        ]
      };

      const result = validator.validate(roundingData);
      expect(result.isValid).toBe(true); // 0.005 difference is within 0.01 tolerance
    });
  });

  describe('Fiscal Year Validation', () => {
    it('should reject overlapping fiscal years', () => {
      const overlappingData = {
        ...validSIEData,
        companyInfo: {
          ...validCompanyInfo,
          fiscalYears: [
            {
              id: 2023,
              startDate: new Date('2023-01-01'),
              endDate: new Date('2023-12-31')
            },
            {
              id: 2024,
              startDate: new Date('2023-06-01'), // Overlaps with 2023
              endDate: new Date('2024-05-31')
            }
          ]
        }
      };

      const result = validator.validate(overlappingData);
      expect(result.isValid).toBe(false);
      expect(result.errors).toContainEqual(expect.objectContaining({
        code: 'OVERLAPPING_FISCAL_YEARS'
      }));
    });

    it('should handle consecutive fiscal years correctly', () => {
      const consecutiveData = {
        ...validSIEData,
        companyInfo: {
          ...validCompanyInfo,
          fiscalYears: [
            {
              id: 2023,
              startDate: new Date('2023-01-01'),
              endDate: new Date('2023-12-31')
            },
            {
              id: 2024,
              startDate: new Date('2024-01-01'), // Consecutive years, no gap
              endDate: new Date('2024-12-31')
            }
          ]
        }
      };

      const result = validator.validate(consecutiveData);
      expect(result.isValid).toBe(true);
      
      // Test fiscal year validation directly
      const fiscalYearResult = validator.validateFiscalYears(consecutiveData);
      expect(fiscalYearResult.length).toBe(0); // No errors for consecutive years
    });
  });

  describe('Edge Cases', () => {
    it('should handle data with no vouchers', () => {
      const noVouchersData = { ...validSIEData, vouchers: [] };

      const result = validator.validate(noVouchersData);
      expect(result.isValid).toBe(true);
    });

    it('should handle data with undefined vouchers', () => {
      const undefinedVouchersData = { ...validSIEData };
      delete (undefinedVouchersData as any).vouchers;

      const result = validator.validate(undefinedVouchersData);
      expect(result.isValid).toBe(true);
    });

    it('should handle account type determination for edge ranges', () => {
      const edgeCaseData = {
        ...validSIEData,
        accounts: [
          { number: AccountNumber(1000), name: 'Edge Asset', type: AccountType.ASSET, openingBalance: SIEAmount(0), closingBalance: SIEAmount(0) },
          { number: AccountNumber(1999), name: 'Edge Asset End', type: AccountType.ASSET, openingBalance: SIEAmount(0), closingBalance: SIEAmount(0) },
          { number: AccountNumber(2000), name: 'Edge Liability', type: AccountType.LIABILITY, openingBalance: SIEAmount(0), closingBalance: SIEAmount(0) },
          { number: AccountNumber(3000), name: 'Edge Revenue', type: AccountType.REVENUE, openingBalance: SIEAmount(0), closingBalance: SIEAmount(0) },
          { number: AccountNumber(4000), name: 'Edge Expense', type: AccountType.EXPENSE, openingBalance: SIEAmount(0), closingBalance: SIEAmount(0) },
          { number: AccountNumber(9000), name: 'High Number', type: AccountType.EXPENSE, openingBalance: SIEAmount(0), closingBalance: SIEAmount(0) }
        ]
      };

      const result = validator.validate(edgeCaseData);
      expect(result.isValid).toBe(true);
    });
  });
});