/**
 * SIE Type 2 Formatter - Periodic Data
 * 
 * SIE Type 2 contains:
 * - All Type 1 features (chart of accounts with balances)
 * - Individual transactions/journal entries
 * - Period-specific data
 * - NO dimensions/cost centers
 * 
 * Use Case: Detailed transaction exports, audit trails
 */

import { BaseSIEFormatter } from './BaseSIEFormatter.js';
import { 
  SIEData, 
  SIEAccount,
  SIEVoucher, 
  SIEDimension,
  ValidationError 
} from '../types/SIETypes.js';
import { SIEVersion } from '../types/SIEEnums.js';
import { SIE_VERSION_FEATURES, SIEFormatFeatures } from '../interfaces/SIEFormatter.js';

export class SIE2Formatter extends BaseSIEFormatter {
  
  /**
   * Get SIE version supported by this formatter
   */
  getVersion(): SIEVersion {
    return SIEVersion.TYPE_2;
  }

  /**
   * Get supported features for SIE Type 2
   */
  getSupportedFeatures(): SIEFormatFeatures {
    return SIE_VERSION_FEATURES[SIEVersion.TYPE_2];
  }

  /**
   * Format header section for SIE Type 2
   */
  formatHeader(data: SIEData): string {
    const lines: string[] = [];
    
    lines.push('#FLAGGA 0');
    lines.push(`#FORMAT ${data.encoding}`);
    lines.push(`#SIETYP ${this.getVersion()}`);
    lines.push(`#PROGRAM "${data.program}" ${data.programVersion}`);
    lines.push(`#GEN ${this.formatDate(data.generatedDate)} ${data.generatedBy}`);
    
    return lines.join('\n');
  }

  /**
   * Format chart of accounts for SIE Type 2
   */
  formatAccounts(accounts: SIEAccount[]): string {
    const lines: string[] = [];
    
    for (const account of accounts) {
      lines.push(`#KONTO ${account.number} "${account.name}"`);
      lines.push(`#KTYP ${account.number} ${account.type}`);
      
      if (account.sru) {
        lines.push(`#SRU ${account.number} ${account.sru}`);
      }
      
      if (account.unit) {
        lines.push(`#ENHET ${account.number} ${account.unit}`);
      }
    }
    
    return lines.join('\n');
  }

  /**
   * Format vouchers for SIE Type 2 - simplified transactions
   */
  formatVouchers(vouchers: SIEVoucher[]): string {
    return this.formatSimplifiedVouchers(vouchers).join('\n');
  }

  /**
   * Format SIE Type 2 data
   * Includes header, accounts, balances, and basic transactions
   */
  override format(data: SIEData): string {
    const lines: string[] = [];
    
    // Header section
    lines.push(this.formatHeader(data));
    
    // Company information (handled in header for Type 2)
    
    // Chart of accounts
    lines.push(this.formatAccounts(data.accounts));
    
    // Opening balances
    lines.push(...this.formatOpeningBalances(data.accounts));
    
    // Vouchers/Transactions (simplified format for Type 2)
    lines.push(...this.formatSimplifiedVouchers(data.vouchers));
    
    // Closing balances
    lines.push(...this.formatClosingBalances(data.accounts));
    
    return lines.join('\n');
  }

  /**
   * Format vouchers in simplified Type 2 format
   * Type 2 includes transactions but with less detail than Type 4
   */
  private formatSimplifiedVouchers(vouchers: SIEVoucher[]): string[] {
    const lines: string[] = [];
    
    for (const voucher of vouchers) {
      // Voucher header - simplified format
      const voucherDate = this.formatDate(voucher.date);
      lines.push(this.formatLine('VER', voucher.series, voucher.number, voucherDate, voucher.description));
      
      lines.push('{'); // Start voucher block
      
      // Transactions - basic format without extensive metadata
      for (const transaction of voucher.transactions) {
        const transactionLine = this.formatTransactionLine(
          transaction.account,
          transaction.amount,
          voucherDate,
          transaction.description || voucher.description
        );
        lines.push(transactionLine);
      }
      
      lines.push('}'); // End voucher block
    }
    
    return lines;
  }

  /**
   * Format transaction line for Type 2
   * Simpler than Type 4 - no objects/dimensions
   */
  private formatTransactionLine(
    account: number,
    amount: number,
    date: string,
    description: string
  ): string {
    const parts = [
      '#TRANS',
      account.toString(),
      '{}', // Empty object specification for Type 2
      this.formatAmount(amount),
      date,
      `"${this.escapeString(description)}"`
    ];
    
    return parts.join(' ');
  }

  /**
   * Format opening balances
   */
  private formatOpeningBalances(accounts: SIEAccount[]): string[] {
    const lines: string[] = [];
    
    for (const account of accounts) {
      if (account.openingBalance !== undefined && account.openingBalance !== 0) {
        lines.push(this.formatLine('IB', 0, account.number, this.formatAmount(account.openingBalance)));
      }
    }
    
    return lines;
  }

  /**
   * Format closing balances
   */
  private formatClosingBalances(accounts: SIEAccount[]): string[] {
    const lines: string[] = [];
    
    for (const account of accounts) {
      if (account.closingBalance !== undefined && account.closingBalance !== 0) {
        lines.push(this.formatLine('UB', 0, account.number, this.formatAmount(account.closingBalance)));
      }
    }
    
    return lines;
  }

  /**
   * Type 2 doesn't include dimensions
   */
  protected override formatDimensions(dimensions: SIEDimension[]): string {
    return ''; // Type 2 has no dimension data
  }

  /**
   * SIE Type 2 specific validation rules
   */
  protected override validateForVersion(data: SIEData): ValidationError[] {
    const errors: ValidationError[] = [];
    
    // Validate that we have both balances and transactions for periodic reporting
    const hasBalances = data.accounts.some(
      account => account.openingBalance !== undefined || account.closingBalance !== undefined
    );
    
    const hasTransactions = data.vouchers && data.vouchers.length > 0;
    
    if (!hasBalances) {
      errors.push({
        code: 'TYPE2_NO_BALANCES',
        message: 'SIE Type 2 should include account balances for complete periodic reporting',
        field: 'accounts',
        severity: 'warning'
      });
    }
    
    if (!hasTransactions) {
      errors.push({
        code: 'TYPE2_NO_TRANSACTIONS',
        message: 'SIE Type 2 should include transaction data for periodic analysis',
        field: 'vouchers',
        severity: 'warning'
      });
    }
    
    // Validate voucher balance for each transaction
    for (const voucher of data.vouchers) {
      const sum = voucher.transactions.reduce((total, trans) => total + trans.amount, 0);
      
      // Check if voucher balances to zero (within 0.01 tolerance for rounding)
      if (Math.abs(sum) > 0.01) {
        errors.push({
          code: 'TYPE2_UNBALANCED_VOUCHER',
          message: `Voucher ${voucher.series}${voucher.number} does not balance (sum: ${sum})`,
          field: `voucher.${voucher.series}${voucher.number}`,
          severity: 'error'
        });
      }
    }
    
    // Validate that transactions fall within the reporting period
    if (data.vouchers.length > 0) {
      const firstFiscalYear = data.companyInfo.fiscalYears?.[0];
      if (firstFiscalYear) {
        const periodStart = firstFiscalYear.startDate;
        const periodEnd = firstFiscalYear.endDate;
        
        const transactionsOutsidePeriod = data.vouchers.filter(voucher => 
          voucher.date < periodStart || voucher.date > periodEnd
        );
        
        if (transactionsOutsidePeriod.length > 0) {
          errors.push({
            code: 'TYPE2_TRANSACTIONS_OUTSIDE_PERIOD',
            message: `${transactionsOutsidePeriod.length} transactions fall outside the fiscal year period`,
            field: 'vouchers',
            severity: 'warning'
          });
        }
      }
    }
    
    return errors;
  }

  /**
   * Format amount for Type 2 (standard precision)
   */
  protected override formatAmount(amount: number): string {
    return amount.toFixed(2);
  }

  /**
   * Escape string for SIE format
   */
  protected override escapeString(str: string): string {
    return str.replace(/"/g, '""');
  }

  /**
   * Format date for SIE format (YYYYMMDD)
   */
  protected override formatDate(date: Date): string {
    const year = date.getFullYear();
    const month = (date.getMonth() + 1).toString().padStart(2, '0');
    const day = date.getDate().toString().padStart(2, '0');
    return `${year}${month}${day}`;
  }
}