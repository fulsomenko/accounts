/**
 * SIE Service Factory
 * Creates properly configured SIE service instances
 * Follows Dependency Injection and Factory patterns
 */

import { SIEService } from '../services/SIEService.js';
import { 
  AccountingSIERepository, 
  SIECompanyConfig,
  createDefaultCompanyConfig 
} from '../repositories/AccountingSIERepository.js';
import { DefaultSIEFormatterFactory } from './SIEFormatterFactory.js';
import { BasicSIEValidator } from '../services/BasicSIEValidator.js';

// Import existing accounting services
import { LedgerService } from '../../accounting/services/ledger-service.js';
import { JournalEntryService } from '../../accounting/services/journal-entry-service.js';

/**
 * Factory for creating SIE services with proper dependency injection
 */
export class SIEServiceFactory {
  
  /**
   * Create a complete SIE export service with all dependencies
   */
  static createExportService(
    ledgerService: LedgerService,
    journalService: JournalEntryService,
    companyConfig?: SIECompanyConfig,
    programName?: string,
    programVersion?: string
  ): SIEService {
    
    // Use provided config or create default
    const config = companyConfig || createDefaultCompanyConfig();
    
    // Create repository with accounting service dependencies
    const repository = new AccountingSIERepository(
      ledgerService,
      journalService,
      config
    );
    
    // Create formatter factory
    const formatterFactory = new DefaultSIEFormatterFactory();
    
    // Create validator
    const validator = new BasicSIEValidator();
    
    // Create and return configured service
    return new SIEService(
      repository,
      formatterFactory,
      validator,
      programName,
      programVersion
    );
  }
  
  /**
   * Create SIE service with custom configuration
   */
  static createCustomService(
    repository: AccountingSIERepository,
    formatterFactory?: DefaultSIEFormatterFactory,
    validator?: BasicSIEValidator,
    programName?: string,
    programVersion?: string
  ): SIEService {
    
    return new SIEService(
      repository,
      formatterFactory || new DefaultSIEFormatterFactory(),
      validator || new BasicSIEValidator(),
      programName,
      programVersion
    );
  }
  
  /**
   * Create repository only (for custom service setup)
   */
  static createRepository(
    ledgerService: LedgerService,
    journalService: JournalEntryService,
    companyConfig: SIECompanyConfig
  ): AccountingSIERepository {
    
    return new AccountingSIERepository(
      ledgerService,
      journalService,
      companyConfig
    );
  }
  
  /**
   * Get default company configuration for development
   */
  static getDefaultCompanyConfig(): SIECompanyConfig {
    return createDefaultCompanyConfig();
  }
  
  /**
   * Create minimal test service (for unit testing)
   */
  static createTestService(): SIEService {
    // Create mock services for testing
    const mockLedgerService = {} as LedgerService;
    const mockJournalService = {} as JournalEntryService;
    
    // Create test configuration
    const testConfig = createDefaultCompanyConfig();
    testConfig.companyName = 'Test Company AB';
    testConfig.organizationNumber = '555555-5555';
    
    return this.createExportService(
      mockLedgerService,
      mockJournalService,
      testConfig,
      'Test Program',
      '0.0.1'
    );
  }
}