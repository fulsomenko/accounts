/**
 * Accounting SIE Data Repository
 * Integrates with existing accounting model to provide SIE export data
 * Follows Dependency Inversion Principle - depends on abstractions
 */

import { 
  SIEDataRepository,
  CompanyInfoProvider,
  AccountDataProvider,
  TransactionDataProvider,
  DimensionDataProvider
} from '../interfaces/SIEDataRepository.js';

import { 
  SIECompanyInfo,
  SIEAccount,
  SIEVoucher,
  SIEDimension,
  DateRange,
  SIEFiscalYear,
  SIETransaction
} from '../types/SIETypes.js';

import { 
  SIEVersion,
  SIEEncoding,
  AccountType,
  SIEFlag,
  SIECurrency,
  ChartType,
  VOUCHER_SERIES,
  VoucherSeries
} from '../types/SIEEnums.js';

import {
  OrganizationNumber,
  AccountNumber,
  VoucherNumber,
  SIEAmount
} from '../types/SIEBrandedTypes.js';

import { SIEDataError } from '../types/SIEErrors.js';

// Import existing accounting services
import { LedgerService } from '../../accounting/services/ledger-service.js';
import { JournalEntryService } from '../../accounting/services/journal-entry-service.js';
import { LedgerAccount, JournalEntry, JournalEntryStatus } from '../../accounting/index.js';

/**
 * Repository implementation that bridges existing accounting model with SIE format
 * Follows Single Responsibility Principle - only handles data access and mapping
 */
export class AccountingSIERepository implements SIEDataRepository {
  
  constructor(
    private ledgerService: LedgerService,
    private journalService: JournalEntryService,
    private companyConfig: SIECompanyConfig
  ) {}

  /**
   * Get all accounting data for SIE export
   */
  async getAccountingData(dateRange: DateRange): Promise<{
    companyInfo: SIECompanyInfo;
    accounts: SIEAccount[];
    vouchers: SIEVoucher[];
    dimensions?: SIEDimension[];
  }> {
    try {
      const [companyInfo, accounts, vouchers, dimensions] = await Promise.all([
        this.getCompanyInfo(),
        this.getAccounts(),
        this.getJournalEntries(dateRange),
        this.supportsDimensions() ? this.getDimensions() : Promise.resolve([])
      ]);

      const baseResult = {
        companyInfo,
        accounts,
        vouchers
      };
      
      // Return with dimensions only if they exist
      return dimensions.length > 0 
        ? { ...baseResult, dimensions }
        : baseResult;
    } catch (error) {
      throw new SIEDataError(
        'Failed to retrieve accounting data for SIE export',
        undefined,
        error instanceof Error ? error : undefined,
        { dateRange }
      );
    }
  }

  /**
   * Get company information for SIE header
   */
  async getCompanyInfo(): Promise<SIECompanyInfo> {
    try {
      const baseCompanyInfo = {
        organizationNumber: OrganizationNumber(this.companyConfig.organizationNumber),
        name: this.companyConfig.companyName,
        fiscalYears: this.companyConfig.fiscalYears,
        currency: this.companyConfig.currency || SIECurrency.SEK,
        chartType: this.companyConfig.chartType || ChartType.BAS2007
      };
      
      // Build company info with optional properties
      let companyInfo: SIECompanyInfo = baseCompanyInfo;
      
      if (this.companyConfig.address) {
        companyInfo = { ...companyInfo, address: this.companyConfig.address };
      }
      
      if (this.companyConfig.taxYear) {
        companyInfo = { ...companyInfo, taxYear: this.companyConfig.taxYear };
      }
      
      return companyInfo;
    } catch (error) {
      throw new SIEDataError(
        'Failed to retrieve company information',
        'companyInfo',
        error instanceof Error ? error : undefined
      );
    }
  }

  /**
   * Get chart of accounts mapped to SIE format
   */
  async getAccounts(): Promise<SIEAccount[]> {
    try {
      const accounts = this.ledgerService.getAllAccounts();
      
      return accounts.map(account => this.mapAccountToSIE(account));
    } catch (error) {
      throw new SIEDataError(
        'Failed to retrieve chart of accounts',
        'accounts',
        error instanceof Error ? error : undefined
      );
    }
  }

  /**
   * Get account balances for a specific date
   */
  async getAccountBalances(date: Date): Promise<Array<{
    account: SIEAccount;
    balance: number;
  }>> {
    try {
      const accounts = await this.getAccounts();
      const balances = accounts.map(account => {
        const balance = this.ledgerService.getAccountBalance(account.number, date);
        return {
          account,
          balance: balance?.current_balance || 0
        };
      });

      return balances;
    } catch (error) {
      throw new SIEDataError(
        'Failed to retrieve account balances',
        'accountBalances',
        error instanceof Error ? error : undefined,
        { date }
      );
    }
  }

  /**
   * Get journal entries for date range mapped to SIE vouchers
   */
  async getJournalEntries(dateRange: DateRange): Promise<SIEVoucher[]> {
    try {
      const journalEntries = await this.journalService.getJournalEntries({
        dateFrom: dateRange.startDate,
        dateTo: dateRange.endDate,
        status: JournalEntryStatus.POSTED
      });

      return journalEntries.map(entry => this.mapJournalEntryToSIEVoucher(entry));
    } catch (error) {
      throw new SIEDataError(
        'Failed to retrieve journal entries',
        'journalEntries',
        error instanceof Error ? error : undefined,
        { dateRange }
      );
    }
  }

  /**
   * Get journal entries as stream for memory efficiency
   */
  async *getJournalEntriesStream(dateRange: DateRange): AsyncGenerator<SIEVoucher[], void, unknown> {
    try {
      // Fetch all journal entries (basic service doesn't support pagination)
      const journalEntries = await this.journalService.getJournalEntries({
        dateFrom: dateRange.startDate,
        dateTo: dateRange.endDate,
        status: JournalEntryStatus.POSTED
      });

      if (journalEntries.length === 0) return;

      const vouchers = journalEntries.map(entry => this.mapJournalEntryToSIEVoucher(entry));
      
      // Yield in batches for memory efficiency
      const batchSize = 1000;
      for (let i = 0; i < vouchers.length; i += batchSize) {
        yield vouchers.slice(i, i + batchSize);
      }
    } catch (error) {
      throw new SIEDataError(
        'Failed to stream journal entries',
        'journalEntriesStream',
        error instanceof Error ? error : undefined,
        { dateRange }
      );
    }
  }

  /**
   * Get dimensions (not implemented in basic accounting model)
   */
  async getDimensions(): Promise<SIEDimension[]> {
    // Basic accounting model doesn't support dimensions yet
    return [];
  }

  /**
   * Check if dimensions are supported
   */
  supportsDimensions(): boolean {
    return false; // Basic accounting model doesn't support dimensions yet
  }

  /**
   * Map internal Account to SIE format
   */
  private mapAccountToSIE(account: LedgerAccount): SIEAccount {
    try {
      return {
        number: AccountNumber(account.account_number),
        name: account.account_name,
        type: this.mapAccountTypeToSIE(account.account_number)
        // SRU codes would need to be configured separately
        // unit: account.unit, // Not in basic model
        // openingBalance and closingBalance could be calculated from ledger if needed
      };
    } catch (error) {
      throw new SIEDataError(
        `Failed to map account ${account.account_number} to SIE format`,
        `account.${account.account_number}`,
        error instanceof Error ? error : undefined,
        { account }
      );
    }
  }

  /**
   * Map journal entry to SIE voucher format
   */
  private mapJournalEntryToSIEVoucher(entry: JournalEntry): SIEVoucher {
    try {
      return {
        series: this.determineSeries(entry),
        number: VoucherNumber(this.extractVoucherNumber(entry.voucher_number)),
        date: entry.entry_date,
        description: entry.description,
        transactions: entry.lines.map(line => this.mapTransactionLineToSIE(line)),
        registrationDate: entry.created_at,
        signature: entry.created_by
      };
    } catch (error) {
      throw new SIEDataError(
        `Failed to map journal entry ${entry.journal_id} to SIE voucher`,
        `journalEntry.${entry.journal_id}`,
        error instanceof Error ? error : undefined,
        { entry }
      );
    }
  }

  /**
   * Map journal entry line to SIE transaction
   */
  private mapTransactionLineToSIE(line: any): SIETransaction {
    const amount = line.debit_amount > 0 ? line.debit_amount : -line.credit_amount;
    
    return {
      account: AccountNumber(line.account_number),
      amount: SIEAmount(amount),
      description: line.description,
      // quantity: line.quantity, // Not in basic model
      // dimensions: {}, // Not in basic model
    };
  }

  /**
   * Map account number to Swedish account type (BAS)
   */
  private mapAccountTypeToSIE(accountNumber: number): AccountType {
    if (accountNumber >= 1000 && accountNumber <= 1999) {
      return AccountType.ASSET;      // Tillgångar
    } else if (accountNumber >= 2000 && accountNumber <= 2999) {
      return AccountType.LIABILITY;  // Skulder och eget kapital
    } else if (accountNumber >= 3000 && accountNumber <= 3999) {
      return AccountType.REVENUE;    // Intäkter
    } else if (accountNumber >= 4000 && accountNumber <= 8999) {
      return AccountType.EXPENSE;    // Kostnader
    } else {
      // Fallback for non-standard account numbers
      return AccountType.EXPENSE;
    }
  }

  /**
   * Determine voucher series based on journal entry characteristics
   */
  private determineSeries(entry: JournalEntry): VoucherSeries {
    // Basic heuristics - could be improved with more metadata
    if (entry.description.toLowerCase().includes('sale') || 
        entry.description.toLowerCase().includes('försäljning')) {
      return VOUCHER_SERIES.SALES;
    } else if (entry.description.toLowerCase().includes('purchase') || 
               entry.description.toLowerCase().includes('inköp')) {
      return VOUCHER_SERIES.PURCHASE;
    } else if (entry.description.toLowerCase().includes('bank')) {
      return VOUCHER_SERIES.BANK;
    } else {
      return VOUCHER_SERIES.MANUAL; // Default to manual entries
    }
  }

  /**
   * Extract numeric voucher number from voucher string
   */
  private extractVoucherNumber(voucherNumber: string): number {
    // Extract number from format like "2025-000001" 
    const match = voucherNumber.match(/(\d+)$/);
    return match ? parseInt(match[1]!, 10) : 1;
  }
}

/**
 * Configuration interface for company information
 */
export interface SIECompanyConfig {
  organizationNumber: string;
  companyName: string;
  address?: {
    contact?: string;
    street?: string;
    postalCode?: string;
    city?: string;
    phone?: string;
  };
  fiscalYears: SIEFiscalYear[];
  currency?: SIECurrency;
  chartType?: ChartType;
  taxYear?: number;
}

/**
 * Default company configuration for development/testing
 */
export const createDefaultCompanyConfig = (): SIECompanyConfig => ({
  organizationNumber: '556789-0123', // Example org number
  companyName: 'Memes Studio AB',
  address: {
    contact: 'Max Lindahl',
    street: 'Utvecklargatan 1',
    postalCode: '123 45',
    city: 'Stockholm',
    phone: '08-123 456 78'
  },
  fiscalYears: [
    {
      id: 0,
      startDate: new Date(2025, 0, 1), // January 1, 2025
      endDate: new Date(2025, 11, 31),  // December 31, 2025
      locked: false
    }
  ],
  currency: SIECurrency.SEK,
  chartType: ChartType.BAS2007,
  taxYear: 2025
});