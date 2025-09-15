// SIE Service Tests
import { describe, it, expect, vi, beforeEach } from 'vitest';
import { SIEService } from './SIEService.js';
import { SIEVersion, SIEEncoding, SIEFlag, AccountType, SIECurrency, ChartType, VOUCHER_SERIES } from '../types/SIEEnums.js';
import { OrganizationNumber, AccountNumber, VoucherNumber, SIEAmount, DimensionNumber, ObjectId } from '../types/SIEBrandedTypes.js';
import type { SIEDataRepository } from '../interfaces/SIEDataRepository.js';
import type { SIEFormatterFactory } from '../factories/SIEFormatterFactory.js';
import type { SIEValidator } from '../interfaces/SIEValidator.js';
import type { 
  SIEData, 
  SIEExportOptions, 
  SIECompanyInfo, 
  SIEAccount, 
  SIEVoucher,
  DateRange,
  SIEAddress
} from '../types/SIETypes.js';

// Mock data
const mockCompanyInfo: SIECompanyInfo = {
  organizationNumber: OrganizationNumber('555555-5555'),
  name: 'Test Company AB',
  address: {
    contact: 'Test Contact',
    street: 'Test Street 123',
    postalCode: '12345',
    city: 'Stockholm',
    phone: '+46-8-123-456-78'
  } as SIEAddress,
  fiscalYears: [{
    id: 1,
    startDate: new Date('2024-01-01'),
    endDate: new Date('2024-12-31')
  }],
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

const mockVouchers: SIEVoucher[] = [
  {
    series: VOUCHER_SERIES.MANUAL,
    number: VoucherNumber(1),
    date: new Date('2024-01-15'),
    description: 'Test transaction',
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

const mockDateRange: DateRange = {
  startDate: new Date('2024-01-01'),
  endDate: new Date('2024-12-31')
};

describe('SIEService', () => {
  let service: SIEService;
  let mockDataRepository: Partial<SIEDataRepository>;
  let mockFormatterFactory: Partial<SIEFormatterFactory>;
  let mockValidator: Partial<SIEValidator>;
  let mockFormatter: any;

  beforeEach(() => {
    // Mock formatter
    mockFormatter = {
      format: vi.fn().mockReturnValue('#FLAGGA 0\n#PROGRAM "Test Program" "1.0.0"\n#FORMAT PC8\n#GEN 20240115\n#SIETYP 4\n')
    };

    // Mock data repository
    mockDataRepository = {
      getAccountingData: vi.fn().mockResolvedValue({
        companyInfo: mockCompanyInfo,
        accounts: mockAccounts,
        vouchers: mockVouchers,
        dimensions: []
      }),
      getCompanyInfo: vi.fn().mockResolvedValue(mockCompanyInfo),
      getAccounts: vi.fn().mockResolvedValue(mockAccounts),
      getJournalEntries: vi.fn().mockResolvedValue(mockVouchers),
      getDimensions: vi.fn().mockResolvedValue([]),
      supportsDimensions: vi.fn().mockReturnValue(false)
    };

    // Mock formatter factory
    mockFormatterFactory = {
      createFormatter: vi.fn().mockReturnValue(mockFormatter),
      getSupportedVersions: vi.fn().mockReturnValue([1, 2, 4])
    };

    // Mock validator
    mockValidator = {
      validate: vi.fn().mockReturnValue({
        isValid: true,
        errors: [],
        warnings: []
      }),
      validateFile: vi.fn().mockReturnValue({
        isValid: true,
        errors: [],
        warnings: []
      }),
      getValidationRules: vi.fn().mockReturnValue(['basic-validation', 'business-rules'])
    };

    service = new SIEService(
      mockDataRepository as SIEDataRepository,
      mockFormatterFactory as SIEFormatterFactory,
      mockValidator as SIEValidator,
      'Test Program',
      '1.0.0'
    );
  });

  describe('Constructor and Basic Properties', () => {
    it('should initialize with correct program information', () => {
      const serviceInfo = service.getServiceInfo();
      expect(serviceInfo.name).toBe('Accounting SIE Service');
      expect(serviceInfo.version).toBe('1.0.0');
      expect(serviceInfo.supportedVersions).toEqual([1, 2, 4]);
      expect(serviceInfo.features).toContain('SIE Type 4 Export');
    });

    it('should get supported export versions', () => {
      const versions = service.getSupportedExportVersions();
      expect(versions).toEqual([1, 2, 4]);
      expect(mockFormatterFactory.getSupportedVersions).toHaveBeenCalled();
    });

    it('should return empty array for import versions (not implemented)', () => {
      const versions = service.getSupportedImportVersions();
      expect(versions).toEqual([]);
    });
  });

  describe('SIE Export Functionality', () => {
    it('should export basic SIE data successfully', async () => {
      const options: SIEExportOptions = {
        version: SIEVersion.TYPE_4,
        encoding: SIEEncoding.PC8,
        dateRange: mockDateRange,
        includeBalances: true,
        includeTransactions: true,
        includeDimensions: false
      };

      const result = await service.export(options);

      expect(result.success).toBe(true);
      expect(result.content).toContain('#FLAGGA 0');
      expect(result.fileName).toContain('.sie');
      expect(result.size).toBeGreaterThan(0);
      expect(result.checksum).toBeDefined();
      expect(result.metadata).toBeDefined();
      expect(result.warnings).toEqual([]);
    });

    it('should generate appropriate filename when not provided', async () => {
      const options: SIEExportOptions = {
        version: SIEVersion.TYPE_4,
        encoding: SIEEncoding.PC8,
        dateRange: mockDateRange,
        includeBalances: false,
        includeTransactions: false,
        includeDimensions: false
      };

      const result = await service.export(options);
      
      // Filename should contain SIE version and .sie extension
      expect(result.fileName).toMatch(/.*_SIE4_.*\.sie$/);
      expect(result.fileName).toContain('consoleuser');
    });

    it('should use provided filename when specified', async () => {
      const options: SIEExportOptions = {
        version: SIEVersion.TYPE_4,
        encoding: SIEEncoding.PC8,
        dateRange: mockDateRange,
        fileName: 'custom-export.sie',
        includeBalances: true,
        includeTransactions: true,
        includeDimensions: false
      };

      const result = await service.export(options);
      
      expect(result.fileName).toBe('custom-export.sie');
    });

    it('should exclude transactions when includeTransactions is false', async () => {
      const options: SIEExportOptions = {
        version: SIEVersion.TYPE_4,
        encoding: SIEEncoding.PC8,
        dateRange: mockDateRange,
        includeBalances: false,
        includeTransactions: false,
        includeDimensions: false
      };

      await service.export(options);

      expect(mockDataRepository.getAccountingData).toHaveBeenCalledWith(mockDateRange);
      expect(mockFormatter.format).toHaveBeenCalledWith(
        expect.objectContaining({
          vouchers: []
        })
      );
    });

    it('should include transactions when includeTransactions is true', async () => {
      const options: SIEExportOptions = {
        version: SIEVersion.TYPE_4,
        encoding: SIEEncoding.PC8,
        dateRange: mockDateRange,
        includeBalances: true,
        includeTransactions: true,
        includeDimensions: false
      };

      await service.export(options);

      expect(mockFormatter.format).toHaveBeenCalledWith(
        expect.objectContaining({
          vouchers: mockVouchers
        })
      );
    });

    it('should handle dimensions when included', async () => {
      const mockDimensions = [
        { number: DimensionNumber(1), name: 'Cost Center', objects: [] },
        { number: DimensionNumber(2), name: 'Project', objects: [] }
      ];

      mockDataRepository.getAccountingData = vi.fn().mockResolvedValue({
        companyInfo: mockCompanyInfo,
        accounts: mockAccounts,
        vouchers: mockVouchers,
        dimensions: mockDimensions
      });

      const options: SIEExportOptions = {
        version: SIEVersion.TYPE_4,
        encoding: SIEEncoding.PC8,
        dateRange: mockDateRange,
        includeBalances: true,
        includeTransactions: true,
        includeDimensions: true
      };

      await service.export(options);

      expect(mockFormatter.format).toHaveBeenCalledWith(
        expect.objectContaining({
          dimensions: mockDimensions
        })
      );
    });
  });

  describe('Export with Progress', () => {
    it('should call progress callback during export', async () => {
      const progressCallback = vi.fn();
      const options: SIEExportOptions = {
        version: SIEVersion.TYPE_4,
        encoding: SIEEncoding.PC8,
        dateRange: mockDateRange,
        includeBalances: true,
        includeTransactions: true,
        includeDimensions: false
      };

      await service.exportWithProgress(options, progressCallback);

      expect(progressCallback).toHaveBeenCalledWith('Initializing export', 0);
      expect(progressCallback).toHaveBeenCalledWith('Fetching company information', 10);
      expect(progressCallback).toHaveBeenCalledWith('Fetching chart of accounts', 20);
      expect(progressCallback).toHaveBeenCalledWith('Fetching journal entries', 40);
      expect(progressCallback).toHaveBeenCalledWith('Building SIE data structure', 70);
      expect(progressCallback).toHaveBeenCalledWith('Validating data', 80);
      expect(progressCallback).toHaveBeenCalledWith('Formatting SIE output', 90);
      expect(progressCallback).toHaveBeenCalledWith('Export complete', 100);
    });

    it('should report error in progress callback when export fails', async () => {
      const progressCallback = vi.fn();
      const options: SIEExportOptions = {
        version: SIEVersion.TYPE_4,
        encoding: SIEEncoding.PC8,
        dateRange: mockDateRange,
        includeBalances: true,
        includeTransactions: true,
        includeDimensions: false
      };

      // Make validation fail
      mockValidator.validate = vi.fn().mockReturnValue({
        isValid: false,
        errors: [{ message: 'Invalid data', code: 'INVALID_DATA' }],
        warnings: []
      });

      await expect(service.exportWithProgress(options, progressCallback))
        .rejects.toThrow();

      expect(progressCallback).toHaveBeenCalledWith('Export failed', 0, expect.any(String));
    });
  });

  describe('Validation', () => {
    it('should validate SIE data', () => {
      const mockData: Partial<SIEData> = {
        version: SIEVersion.TYPE_4,
        encoding: SIEEncoding.PC8,
        accounts: mockAccounts,
        vouchers: mockVouchers
      };

      const result = service.validate(mockData as SIEData);
      
      expect(result.isValid).toBe(true);
      expect(mockValidator.validate).toHaveBeenCalledWith(mockData);
    });

    it('should validate SIE data and return boolean result', () => {
      const mockData: Partial<SIEData> = {
        version: SIEVersion.TYPE_4,
        accounts: mockAccounts
      };

      const result = service.validate(mockData as SIEData);
      
      expect(result.isValid).toBe(true);
      expect(mockValidator.validate).toHaveBeenCalledWith(mockData);
    });

    it('should throw validation error when data is invalid', async () => {
      mockValidator.validate = vi.fn().mockReturnValue({
        isValid: false,
        errors: [{ message: 'Missing required field', code: 'MISSING_FIELD' }],
        warnings: []
      });

      const options: SIEExportOptions = {
        version: SIEVersion.TYPE_4,
        encoding: SIEEncoding.PC8,
        dateRange: mockDateRange,
        includeBalances: true,
        includeTransactions: true,
        includeDimensions: false
      };

      await expect(service.export(options)).rejects.toThrow('SIE export failed');
    });
  });

  describe('Import Operations (Not Implemented)', () => {
    it('should throw error for import operations', async () => {
      const mockFile = {
        fileName: 'test.sie',
        content: 'mock content',
        size: 100
      };

      await expect(service.import(mockFile)).rejects.toThrow('SIE import is not yet implemented');
    });

    it('should throw error for parse operations', async () => {
      await expect(service.parse('mock content')).rejects.toThrow('SIE parsing is not yet implemented');
    });
  });

  describe('Metadata Generation', () => {
    it('should generate correct metadata for export', async () => {
      const options: SIEExportOptions = {
        version: SIEVersion.TYPE_4,
        encoding: SIEEncoding.PC8,
        dateRange: mockDateRange,
        includeBalances: true,
        includeTransactions: true,
        includeDimensions: false
      };

      const result = await service.export(options);
      
      expect(result.metadata.version).toBe(SIEVersion.TYPE_4);
      expect(result.metadata.encoding).toBe(SIEEncoding.PC8);
      expect(result.metadata.accountCount).toBe(2);
      expect(result.metadata.voucherCount).toBe(1);
      expect(result.metadata.transactionCount).toBe(2);
      expect(result.metadata.dimensionCount).toBe(0);
      expect(result.metadata.dateRange).toBeDefined();
      expect(result.metadata.generatedAt).toBeInstanceOf(Date);
    });

    it('should calculate checksum for content', async () => {
      const options: SIEExportOptions = {
        version: SIEVersion.TYPE_4,
        encoding: SIEEncoding.PC8,
        dateRange: mockDateRange,
        includeBalances: true,
        includeTransactions: true,
        includeDimensions: false
      };

      const result = await service.export(options);
      
      expect(result.checksum).toBeDefined();
      expect(typeof result.checksum).toBe('string');
      expect(result.checksum.length).toBeGreaterThan(0);
    });
  });

  describe('Error Handling', () => {
    it('should handle repository errors gracefully', async () => {
      mockDataRepository.getAccountingData = vi.fn().mockRejectedValue(new Error('Database connection failed'));

      const options: SIEExportOptions = {
        version: SIEVersion.TYPE_4,
        encoding: SIEEncoding.PC8,
        dateRange: mockDateRange,
        includeBalances: true,
        includeTransactions: true,
        includeDimensions: false
      };

      await expect(service.export(options)).rejects.toThrow('SIE export failed');
    });

    it('should handle formatter factory errors', async () => {
      mockFormatterFactory.createFormatter = vi.fn().mockImplementation(() => {
        throw new Error('Unsupported SIE version');
      });

      const options: SIEExportOptions = {
        version: SIEVersion.TYPE_4,
        encoding: SIEEncoding.PC8,
        dateRange: mockDateRange,
        includeBalances: true,
        includeTransactions: true,
        includeDimensions: false
      };

      await expect(service.export(options)).rejects.toThrow('SIE export failed');
    });
  });

  describe('Edge Cases', () => {
    it('should handle empty vouchers correctly', async () => {
      mockDataRepository.getAccountingData = vi.fn().mockResolvedValue({
        companyInfo: mockCompanyInfo,
        accounts: mockAccounts,
        vouchers: [],
        dimensions: []
      });

      const options: SIEExportOptions = {
        version: SIEVersion.TYPE_4,
        encoding: SIEEncoding.PC8,
        dateRange: mockDateRange,
        includeBalances: true,
        includeTransactions: true,
        includeDimensions: false
      };

      const result = await service.export(options);
      
      expect(result.success).toBe(true);
      expect(result.metadata.voucherCount).toBe(0);
      expect(result.metadata.transactionCount).toBe(0);
    });

    it('should handle empty content checksum', async () => {
      mockFormatter.format = vi.fn().mockReturnValue('');

      const options: SIEExportOptions = {
        version: SIEVersion.TYPE_4,
        encoding: SIEEncoding.PC8,
        dateRange: mockDateRange,
        includeBalances: true,
        includeTransactions: true,
        includeDimensions: false
      };

      const result = await service.export(options);
      
      expect(result.checksum).toBe('0');
    });
  });
});