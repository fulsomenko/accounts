// SIE (Standard Import/Export) Format Export Service
// Compliant with SIE Type 4I - Export of accounting data for Swedish tax authorities
import { 
  LedgerService,
  JournalEntryService,
  JournalEntry,
  JournalEntryStatus,
  LedgerAccount,
  LedgerTransaction
} from '../index.js';
import { getAccountByNumber } from '../types/chart-of-accounts.js';

export interface SIEExportOptions {
  companyName: string;
  organizationNumber: string; // Swedish org number (10 digits)
  accountingYear: number;
  periodStart: Date;
  periodEnd: Date;
  includeTransactions?: boolean;
  includeBalances?: boolean;
}

export interface SIEExportResult {
  sieContent: string;
  filename: string;
  generatedAt: Date;
  totalTransactions: number;
  totalAccounts: number;
}

export class SIEExportService {
  private ledgerService: LedgerService;
  private journalService: JournalEntryService;

  constructor(ledgerService: LedgerService, journalService: JournalEntryService) {
    this.ledgerService = ledgerService;
    this.journalService = journalService;
  }

  /**
   * Export accounting data in SIE format
   */
  async exportSIE(options: SIEExportOptions): Promise<SIEExportResult> {
    const { 
      companyName,
      organizationNumber,
      accountingYear,
      periodStart,
      periodEnd,
      includeTransactions = true,
      includeBalances = true
    } = options;

    // Validate Swedish organization number format
    if (!/^\d{10}$/.test(organizationNumber)) {
      throw new Error('Organization number must be 10 digits');
    }

    const lines: string[] = [];
    let totalTransactions = 0;
    let totalAccounts = 0;

    // SIE Header
    lines.push('#FLAGGA 0'); // SIE type 4I
    lines.push(`#PROGRAM "Accounting System" 1.0`);
    lines.push(`#FORMAT PC8`); // Character encoding
    lines.push(`#GEN ${this.formatSIEDate(new Date())}`); // Generation date
    lines.push(`#SIETYP 4`); // Type 4 - Periodic balance and transactions

    // Company information
    lines.push(`#FNAMN "${this.escapeSIEString(companyName)}"`);
    lines.push(`#ORGNR ${organizationNumber}`);

    // Accounting year
    const yearStart = new Date(accountingYear, 0, 1); // January 1st
    const yearEnd = new Date(accountingYear, 11, 31); // December 31st
    lines.push(`#RAR 0 ${this.formatSIEDate(yearStart)} ${this.formatSIEDate(yearEnd)}`);

    // Chart of accounts
    const accounts = this.ledgerService.getAllAccounts();
    totalAccounts = accounts.length;

    for (const account of accounts) {
      if (account.is_active) {
        lines.push(`#KONTO ${account.account_number} "${this.escapeSIEString(account.account_name)}"`);
        
        // Account type classification for SIE
        const sieType = this.mapAccountTypeToSIE(account.account_number);
        if (sieType) {
          lines.push(`#KTYP ${account.account_number} ${sieType}`);
        }
      }
    }

    // Opening balances (if requested)
    if (includeBalances) {
      const openingBalances = await this.getOpeningBalances(periodStart);
      for (const balance of openingBalances) {
        if (balance.balance !== 0) {
          lines.push(`#IB 0 ${balance.account_number} ${this.formatSIEAmount(balance.balance)}`);
        }
      }
    }

    // Transactions (if requested)
    if (includeTransactions) {
      const journalEntries = await this.journalService.getJournalEntries({
        status: JournalEntryStatus.POSTED,
        dateFrom: periodStart,
        dateTo: periodEnd
      });

      totalTransactions = journalEntries.length;

      for (const entry of journalEntries) {
        await this.addJournalEntryToSIE(lines, entry);
      }
    }

    // Closing balances (if requested)
    if (includeBalances) {
      const closingBalances = await this.getClosingBalances(periodEnd);
      for (const balance of closingBalances) {
        if (balance.balance !== 0) {
          lines.push(`#UB 0 ${balance.account_number} ${this.formatSIEAmount(balance.balance)}`);
        }
      }
    }

    // Generate filename
    const filename = `sie_export_${organizationNumber}_${accountingYear}_${this.formatDateForFilename(new Date())}.se`;

    return {
      sieContent: lines.join('\n'),
      filename,
      generatedAt: new Date(),
      totalTransactions,
      totalAccounts
    };
  }

  /**
   * Add a journal entry to SIE format
   */
  private async addJournalEntryToSIE(lines: string[], entry: JournalEntry): Promise<void> {
    // Validate entry is balanced
    const validation = await this.journalService.validateJournalEntry(entry);
    if (!validation.is_valid) {
      console.warn(`Skipping unbalanced journal entry: ${entry.journal_id}`);
      return;
    }

    // Start voucher (VER)
    const voucherSeries = 'A'; // Default voucher series
    const voucherNumber = entry.voucher_number.replace(/^\d{4}-/, ''); // Remove year prefix
    const transactionDate = this.formatSIEDate(entry.entry_date);
    
    lines.push(`#VER "${voucherSeries}" "${voucherNumber}" ${transactionDate} "${this.escapeSIEString(entry.description)}"`);
    lines.push('{'); // Start voucher block

    // Add transaction lines
    for (const line of entry.lines) {
      const amount = line.debit_amount > 0 ? line.debit_amount : -line.credit_amount;
      const description = this.escapeSIEString(line.description);
      
      let transLine = `#TRANS ${line.account_number} {} ${this.formatSIEAmount(amount)} ${transactionDate} "${description}"`;
      
      // Add optional reference
      if (entry.reference) {
        transLine += ` "${this.escapeSIEString(entry.reference)}"`;
      }
      
      lines.push(transLine);
    }

    lines.push('}'); // End voucher block
  }

  /**
   * Get opening balances for period
   */
  private async getOpeningBalances(periodStart: Date): Promise<Array<{account_number: number, balance: number}>> {
    const balances: Array<{account_number: number, balance: number}> = [];
    const accounts = this.ledgerService.getAllAccounts();
    
    // Calculate balance one day before period start
    const dayBefore = new Date(periodStart);
    dayBefore.setDate(dayBefore.getDate() - 1);
    
    for (const account of accounts) {
      const balance = this.ledgerService.getAccountBalance(account.account_number, dayBefore);
      if (balance && balance.current_balance !== 0) {
        balances.push({
          account_number: account.account_number,
          balance: balance.current_balance
        });
      }
    }
    
    return balances;
  }

  /**
   * Get closing balances for period
   */
  private async getClosingBalances(periodEnd: Date): Promise<Array<{account_number: number, balance: number}>> {
    const balances: Array<{account_number: number, balance: number}> = [];
    const accounts = this.ledgerService.getAllAccounts();
    
    for (const account of accounts) {
      const balance = this.ledgerService.getAccountBalance(account.account_number, periodEnd);
      if (balance && balance.current_balance !== 0) {
        balances.push({
          account_number: account.account_number,
          balance: balance.current_balance
        });
      }
    }
    
    return balances;
  }

  /**
   * Map account number to SIE account type
   */
  private mapAccountTypeToSIE(accountNumber: number): string | null {
    // Swedish BAS account number ranges to SIE types
    if (accountNumber >= 1000 && accountNumber <= 1999) return 'T'; // Tillgångar (Assets)
    if (accountNumber >= 2000 && accountNumber <= 2999) return 'S'; // Skulder (Liabilities)
    if (accountNumber >= 3000 && accountNumber <= 3999) return 'K'; // Kapital (Equity)
    if (accountNumber >= 4000 && accountNumber <= 4999) return 'I'; // Intäkter (Revenue)
    if (accountNumber >= 5000 && accountNumber <= 5999) return 'K'; // Kostnadsmaterial (Cost of goods)
    if (accountNumber >= 6000 && accountNumber <= 7999) return 'K'; // Kostnader (Expenses)
    if (accountNumber >= 8000 && accountNumber <= 8999) return 'K'; // Kostnader (Expenses)
    
    return null; // Unknown type
  }

  /**
   * Format date for SIE format (YYYYMMDD)
   */
  private formatSIEDate(date: Date): string {
    const year = date.getFullYear();
    const month = (date.getMonth() + 1).toString().padStart(2, '0');
    const day = date.getDate().toString().padStart(2, '0');
    return `${year}${month}${day}`;
  }

  /**
   * Format amount for SIE (2 decimal places, no thousands separator)
   */
  private formatSIEAmount(amount: number): string {
    return amount.toFixed(2);
  }

  /**
   * Format date for filename (YYYY-MM-DD)
   */
  private formatDateForFilename(date: Date): string {
    const year = date.getFullYear();
    const month = (date.getMonth() + 1).toString().padStart(2, '0');
    const day = date.getDate().toString().padStart(2, '0');
    return `${year}-${month}-${day}`;
  }

  /**
   * Escape string for SIE format
   */
  private escapeSIEString(str: string): string {
    return str.replace(/"/g, '""'); // Escape quotes by doubling them
  }

  /**
   * Validate SIE export options
   */
  validateExportOptions(options: SIEExportOptions): { isValid: boolean; errors: string[] } {
    const errors: string[] = [];

    // Required fields
    if (!options.companyName?.trim()) {
      errors.push('Company name is required');
    }

    if (!options.organizationNumber?.trim()) {
      errors.push('Organization number is required');
    } else if (!/^\d{10}$/.test(options.organizationNumber)) {
      errors.push('Organization number must be exactly 10 digits');
    }

    if (!options.accountingYear || options.accountingYear < 1900 || options.accountingYear > 2100) {
      errors.push('Accounting year must be between 1900 and 2100');
    }

    if (!options.periodStart) {
      errors.push('Period start date is required');
    }

    if (!options.periodEnd) {
      errors.push('Period end date is required');
    }

    if (options.periodStart && options.periodEnd && options.periodStart >= options.periodEnd) {
      errors.push('Period start must be before period end');
    }

    return {
      isValid: errors.length === 0,
      errors
    };
  }

  /**
   * Generate SIE export summary
   */
  async generateExportSummary(options: SIEExportOptions): Promise<{
    totalJournalEntries: number;
    totalTransactions: number;
    totalAccounts: number;
    dateRange: string;
    estimatedFileSize: number;
  }> {
    const journalEntries = await this.journalService.getJournalEntries({
      status: JournalEntryStatus.POSTED,
      dateFrom: options.periodStart,
      dateTo: options.periodEnd
    });

    const accounts = this.ledgerService.getAllAccounts().filter(a => a.is_active);
    
    let totalTransactions = 0;
    for (const entry of journalEntries) {
      totalTransactions += entry.lines.length;
    }

    // Rough estimate of file size (bytes)
    const estimatedLinesPerEntry = 10; // Header + lines + closing
    const estimatedBytesPerLine = 80;
    const estimatedFileSize = (accounts.length + journalEntries.length * estimatedLinesPerEntry) * estimatedBytesPerLine;

    return {
      totalJournalEntries: journalEntries.length,
      totalTransactions,
      totalAccounts: accounts.length,
      dateRange: `${options.periodStart.toDateString()} - ${options.periodEnd.toDateString()}`,
      estimatedFileSize
    };
  }
}