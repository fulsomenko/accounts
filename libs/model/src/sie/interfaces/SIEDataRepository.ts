/**
 * SIE Data Repository Interface
 * Provides abstraction for accessing accounting data for SIE export
 * Follows Dependency Inversion Principle - high-level modules depend on this abstraction
 */

import { 
  SIECompanyInfo, 
  SIEAccount, 
  SIEVoucher, 
  SIEDimension,
  DateRange 
} from '../types/SIETypes.js';

/**
 * Main data repository interface for SIE operations
 * Aggregates all data access needs in one place
 */
export interface SIEDataRepository extends 
  CompanyInfoProvider,
  AccountDataProvider, 
  TransactionDataProvider,
  DimensionDataProvider {
  
  /**
   * Get all accounting data for SIE export
   */
  getAccountingData(dateRange: DateRange): Promise<{
    companyInfo: SIECompanyInfo;
    accounts: SIEAccount[];
    vouchers: SIEVoucher[];
    dimensions?: SIEDimension[];
  }>;
}

/**
 * Company information provider
 * Follows Interface Segregation Principle - focused interface
 */
export interface CompanyInfoProvider {
  /**
   * Get company information for SIE header
   */
  getCompanyInfo(): Promise<SIECompanyInfo>;
}

/**
 * Account data provider
 * Follows Interface Segregation Principle - focused interface
 */
export interface AccountDataProvider {
  /**
   * Get chart of accounts
   */
  getAccounts(): Promise<SIEAccount[]>;
  
  /**
   * Get account balances for a specific date
   */
  getAccountBalances(date: Date): Promise<Array<{
    account: SIEAccount;
    balance: number;
  }>>;
}

/**
 * Transaction data provider
 * Follows Interface Segregation Principle - focused interface
 */
export interface TransactionDataProvider {
  /**
   * Get journal entries for a date range
   */
  getJournalEntries(dateRange: DateRange): Promise<SIEVoucher[]>;
  
  /**
   * Get journal entries as a stream for memory efficiency
   */
  getJournalEntriesStream(dateRange: DateRange): AsyncGenerator<SIEVoucher[], void, unknown>;
}

/**
 * Dimension data provider (cost centers, projects)
 * Follows Interface Segregation Principle - focused interface
 */
export interface DimensionDataProvider {
  /**
   * Get all dimensions (cost centers, projects, etc.)
   */
  getDimensions(): Promise<SIEDimension[]>;
  
  /**
   * Check if dimensions are supported
   */
  supportsDimensions(): boolean;
}