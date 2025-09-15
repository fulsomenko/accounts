// SIE Service Factory Tests
import { describe, it, expect, vi, beforeEach } from 'vitest';
import { SIEServiceFactory } from './SIEServiceFactory.js';
import { SIEService } from '../services/SIEService.js';
import { AccountingSIERepository } from '../repositories/AccountingSIERepository.js';
import { DefaultSIEFormatterFactory } from './SIEFormatterFactory.js';
import { BasicSIEValidator } from '../services/BasicSIEValidator.js';
import type { LedgerService } from '../../accounting/services/ledger-service.js';
import type { JournalEntryService } from '../../accounting/services/journal-entry-service.js';
import type { SIECompanyConfig } from '../repositories/AccountingSIERepository.js';

// Mock services
const createMockLedgerService = (): Partial<LedgerService> => ({
  generateTrialBalance: vi.fn(),
  generateBalanceSheet: vi.fn(),
  generateIncomeStatement: vi.fn(),
  postJournalEntry: vi.fn()
});

const createMockJournalService = (): Partial<JournalEntryService> => ({
  createJournalEntry: vi.fn(),
  getJournalEntries: vi.fn(),
  postJournalEntry: vi.fn(),
  validateJournalEntry: vi.fn()
});

describe('SIEServiceFactory', () => {
  let mockLedgerService: LedgerService;
  let mockJournalService: JournalEntryService;

  beforeEach(() => {
    mockLedgerService = createMockLedgerService() as LedgerService;
    mockJournalService = createMockJournalService() as JournalEntryService;
  });

  describe('createExportService', () => {
    it('should create SIE service with default configuration', () => {
      const service = SIEServiceFactory.createExportService(
        mockLedgerService,
        mockJournalService
      );

      expect(service).toBeInstanceOf(SIEService);
      
      // Test that service is properly configured
      const serviceInfo = service.getServiceInfo();
      expect(serviceInfo.name).toBe('Accounting SIE Service');
      expect(serviceInfo.supportedVersions).toContain(1);
      expect(serviceInfo.supportedVersions).toContain(4);
    });

    it('should create SIE service with custom company config', () => {
      const customConfig: SIECompanyConfig = {
        companyName: 'Custom Company AB',
        organizationNumber: '123456-7890',
        address: {
          contact: 'Custom Contact',
          street: 'Custom Street 123',
          postalCode: '41111',
          city: 'Göteborg',
          phone: '+46-31-123-456-78'
        },
        fiscalYears: [{
          id: 0,
          startDate: new Date(2024, 0, 1),
          endDate: new Date(2024, 11, 31)
        }]
      };

      const service = SIEServiceFactory.createExportService(
        mockLedgerService,
        mockJournalService,
        customConfig
      );

      expect(service).toBeInstanceOf(SIEService);
      
      // Verify service is configured
      const serviceInfo = service.getServiceInfo();
      expect(serviceInfo.name).toBe('Accounting SIE Service');
    });

    it('should create SIE service with custom program information', () => {
      const service = SIEServiceFactory.createExportService(
        mockLedgerService,
        mockJournalService,
        undefined,
        'Custom Accounting System',
        '2.1.0'
      );

      expect(service).toBeInstanceOf(SIEService);
      
      const serviceInfo = service.getServiceInfo();
      expect(serviceInfo.version).toBe('2.1.0');
    });

    it('should create service with all custom parameters', () => {
      const customConfig: SIECompanyConfig = {
        companyName: 'Full Custom AB',
        organizationNumber: '999888-7777',
        address: {
          contact: 'Full Custom Contact',
          street: 'Innovation Street 456',
          postalCode: '21100',
          city: 'Malmö',
          phone: '+46-40-987-654-32'
        },
        fiscalYears: [{
          id: 0,
          startDate: new Date(2024, 0, 1),
          endDate: new Date(2024, 11, 31)
        }]
      };

      const service = SIEServiceFactory.createExportService(
        mockLedgerService,
        mockJournalService,
        customConfig,
        'Enterprise Accounting',
        '3.0.0'
      );

      expect(service).toBeInstanceOf(SIEService);
      
      const serviceInfo = service.getServiceInfo();
      expect(serviceInfo.version).toBe('3.0.0');
      expect(serviceInfo.features).toContain('SIE Type 4 Export');
    });
  });

  describe('createCustomService', () => {
    it('should create service with custom repository', () => {
      const defaultConfig = SIEServiceFactory.getDefaultCompanyConfig();
      const repository = new AccountingSIERepository(
        mockLedgerService,
        mockJournalService,
        defaultConfig
      );

      const service = SIEServiceFactory.createCustomService(repository);
      expect(service).toBeInstanceOf(SIEService);
    });

    it('should create service with custom formatter factory', () => {
      const defaultConfig = SIEServiceFactory.getDefaultCompanyConfig();
      const repository = new AccountingSIERepository(
        mockLedgerService,
        mockJournalService,
        defaultConfig
      );
      const customFormatterFactory = new DefaultSIEFormatterFactory();

      const service = SIEServiceFactory.createCustomService(
        repository,
        customFormatterFactory
      );

      expect(service).toBeInstanceOf(SIEService);
      expect(service.getSupportedExportVersions()).toContain(4);
    });

    it('should create service with custom validator', () => {
      const defaultConfig = SIEServiceFactory.getDefaultCompanyConfig();
      const repository = new AccountingSIERepository(
        mockLedgerService,
        mockJournalService,
        defaultConfig
      );
      const customValidator = new BasicSIEValidator();

      const service = SIEServiceFactory.createCustomService(
        repository,
        undefined,
        customValidator
      );

      expect(service).toBeInstanceOf(SIEService);
    });

    it('should create service with all custom components', () => {
      const defaultConfig = SIEServiceFactory.getDefaultCompanyConfig();
      const repository = new AccountingSIERepository(
        mockLedgerService,
        mockJournalService,
        defaultConfig
      );
      const formatterFactory = new DefaultSIEFormatterFactory();
      const validator = new BasicSIEValidator();

      const service = SIEServiceFactory.createCustomService(
        repository,
        formatterFactory,
        validator,
        'Custom Program',
        '1.2.3'
      );

      expect(service).toBeInstanceOf(SIEService);
      
      const serviceInfo = service.getServiceInfo();
      expect(serviceInfo.version).toBe('1.2.3');
    });

    it('should use default components when not provided', () => {
      const defaultConfig = SIEServiceFactory.getDefaultCompanyConfig();
      const repository = new AccountingSIERepository(
        mockLedgerService,
        mockJournalService,
        defaultConfig
      );

      // Pass undefined for optional components
      const service = SIEServiceFactory.createCustomService(
        repository,
        undefined, // Should use default formatter factory
        undefined  // Should use default validator
      );

      expect(service).toBeInstanceOf(SIEService);
      expect(service.getSupportedExportVersions()).toContain(4);
    });
  });

  describe('createRepository', () => {
    it('should create repository with provided services', () => {
      const config: SIECompanyConfig = {
        companyName: 'Test Company',
        organizationNumber: '555555-5555',
        address: {
          contact: 'Test Contact',
          street: 'Test Address',
          postalCode: '11111',
          city: 'Stockholm',
          phone: '+46-8-123456'
        },
        fiscalYears: [{
          id: 0,
          startDate: new Date(2024, 0, 1),
          endDate: new Date(2024, 11, 31)
        }]
      };

      const repository = SIEServiceFactory.createRepository(
        mockLedgerService,
        mockJournalService,
        config
      );

      expect(repository).toBeInstanceOf(AccountingSIERepository);
    });

    it('should create repository with different configurations', () => {
      const config1: SIECompanyConfig = {
        companyName: 'Company One AB',
        organizationNumber: '111111-1111',
        address: {
          contact: 'Contact One',
          street: 'Address One',
          postalCode: '11111',
          city: 'Stockholm',
          phone: '+46-8-111111'
        },
        fiscalYears: [{ id: 0, startDate: new Date(2024, 0, 1), endDate: new Date(2024, 11, 31) }]
      };

      const config2: SIECompanyConfig = {
        companyName: 'Company Two AB',
        organizationNumber: '222222-2222',
        address: {
          contact: 'Contact Two',
          street: 'Address Two',
          postalCode: '22222',
          city: 'Göteborg',
          phone: '+46-31-222222'
        },
        fiscalYears: [{ id: 0, startDate: new Date(2024, 0, 1), endDate: new Date(2024, 11, 31) }]
      };

      const repository1 = SIEServiceFactory.createRepository(
        mockLedgerService,
        mockJournalService,
        config1
      );

      const repository2 = SIEServiceFactory.createRepository(
        mockLedgerService,
        mockJournalService,
        config2
      );

      expect(repository1).toBeInstanceOf(AccountingSIERepository);
      expect(repository2).toBeInstanceOf(AccountingSIERepository);
      expect(repository1).not.toBe(repository2);
    });
  });

  describe('getDefaultCompanyConfig', () => {
    it('should return valid default configuration', () => {
      const config = SIEServiceFactory.getDefaultCompanyConfig();
      
      expect(config).toBeDefined();
      expect(config.companyName).toBeDefined();
      expect(config.organizationNumber).toBeDefined();
      expect(config.address).toBeDefined();
      expect(config.address?.city).toBeDefined();
      expect(config.address?.postalCode).toBeDefined();
      expect(config.address?.phone).toBeDefined();
    });

    it('should return consistent default configuration', () => {
      const config1 = SIEServiceFactory.getDefaultCompanyConfig();
      const config2 = SIEServiceFactory.getDefaultCompanyConfig();
      
      expect(config1.companyName).toBe(config2.companyName);
      expect(config1.organizationNumber).toBe(config2.organizationNumber);
      expect(config1.address?.city).toBe(config2.address?.city);
    });

    it('should return modifiable configuration objects', () => {
      const config1 = SIEServiceFactory.getDefaultCompanyConfig();
      const config2 = SIEServiceFactory.getDefaultCompanyConfig();
      
      // Modify one config
      config1.companyName = 'Modified Company';
      
      // Other config should remain unchanged
      expect(config2.companyName).not.toBe('Modified Company');
    });
  });

  describe('createTestService', () => {
    it('should create test service for unit testing', () => {
      const testService = SIEServiceFactory.createTestService();
      
      expect(testService).toBeInstanceOf(SIEService);
      
      const serviceInfo = testService.getServiceInfo();
      expect(serviceInfo.version).toBe('0.0.1');
      expect(serviceInfo.supportedVersions).toContain(4);
    });

    it('should create test service with test configuration', () => {
      const testService = SIEServiceFactory.createTestService();
      
      expect(testService).toBeInstanceOf(SIEService);
      
      // Verify it's properly configured for testing
      const serviceInfo = testService.getServiceInfo();
      expect(serviceInfo.name).toBe('Accounting SIE Service');
      expect(serviceInfo.features).toContain('SIE Type 4 Export');
    });

    it('should create different instances on repeated calls', () => {
      const service1 = SIEServiceFactory.createTestService();
      const service2 = SIEServiceFactory.createTestService();
      
      expect(service1).toBeInstanceOf(SIEService);
      expect(service2).toBeInstanceOf(SIEService);
      expect(service1).not.toBe(service2);
    });
  });

  describe('Integration', () => {
    it('should create working service that can be queried', () => {
      const service = SIEServiceFactory.createExportService(
        mockLedgerService,
        mockJournalService
      );

      // Test basic functionality
      expect(service.getSupportedExportVersions()).toEqual([1, 2, 3, 4]);
      expect(service.getSupportedImportVersions()).toEqual([]);
      
      const serviceInfo = service.getServiceInfo();
      expect(serviceInfo.features).toContain('SIE Type 4 Export');
      expect(serviceInfo.features).toContain('Swedish BAS Chart of Accounts');
    });

    it('should create service with working validation', () => {
      const service = SIEServiceFactory.createExportService(
        mockLedgerService,
        mockJournalService
      );

      // Test validation functionality
      const mockSIEData = {
        version: 4,
        encoding: 'PC8',
        accounts: [],
        vouchers: []
      } as any;

      expect(() => service.validate(mockSIEData)).not.toThrow();
    });

    it('should handle factory method chaining', () => {
      const config = SIEServiceFactory.getDefaultCompanyConfig();
      config.companyName = 'Chaining Test AB';
      
      const repository = SIEServiceFactory.createRepository(
        mockLedgerService,
        mockJournalService,
        config
      );
      
      const service = SIEServiceFactory.createCustomService(
        repository,
        new DefaultSIEFormatterFactory(),
        new BasicSIEValidator(),
        'Chained Program',
        '1.0.0'
      );

      expect(service).toBeInstanceOf(SIEService);
      
      const serviceInfo = service.getServiceInfo();
      expect(serviceInfo.version).toBe('1.0.0');
    });
  });

  describe('Error Handling', () => {
    it('should handle null services gracefully in test service', () => {
      // createTestService uses mock services internally
      const service = SIEServiceFactory.createTestService();
      expect(service).toBeInstanceOf(SIEService);
    });
  });
});