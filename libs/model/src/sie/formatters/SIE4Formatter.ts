/**
 * SIE Type 4 Formatter
 * Formats accounting data to SIE Type 4 format (complete transaction data)
 * Follows Single Responsibility Principle - only formats SIE Type 4
 */

import { BaseSIEFormatter } from './BaseSIEFormatter.js';
import { SIEFormatFeatures, SIE_VERSION_FEATURES } from '../interfaces/SIEFormatter.js';
import { 
  SIEData, 
  SIEVersion, 
  SIEAccount, 
  SIEVoucher,
  SIEDimension,
  ValidationError 
} from '../types/SIETypes.js';
import { AccountNumber } from '../types/SIEBrandedTypes.js';

/**
 * SIE Type 4 formatter implementation
 * Type 4 includes: header, accounts, balances, transactions, dimensions
 */
export class SIE4Formatter extends BaseSIEFormatter {
  
  getVersion(): SIEVersion {
    return SIEVersion.TYPE_4;
  }
  
  getSupportedFeatures(): SIEFormatFeatures {
    return SIE_VERSION_FEATURES[SIEVersion.TYPE_4];
  }

  /**
   * Format SIE4 header section
   */
  formatHeader(data: SIEData): string {
    const lines: string[] = [];
    const company = data.companyInfo;
    
    // Required header fields
    lines.push(this.formatLine('FLAGGA', data.flag || 0));
    lines.push(this.formatLine('FORMAT', data.encoding));
    lines.push(this.formatLine('SIETYP', this.getVersion()));
    lines.push(this.formatLine('PROGRAM', data.program, data.programVersion));
    lines.push(this.formatLine('GEN', this.formatDate(data.generatedDate), data.generatedBy));
    
    // Company information
    lines.push(this.formatLine('FNAMN', company.name));
    lines.push(this.formatLine('ORGNR', company.organizationNumber));
    
    // Optional company address
    if (company.address) {
      const addr = company.address;
      const addressParts = [
        addr.contact,
        addr.street, 
        addr.postalCode && addr.city ? `${addr.postalCode} ${addr.city}` : undefined,
        addr.phone
      ].filter(Boolean);
      
      if (addressParts.length > 0) {
        lines.push(this.formatLine('ADRESS', ...addressParts));
      }
    }
    
    // Fiscal years
    company.fiscalYears.forEach(fy => {
      lines.push(this.formatLine('RAR', 
        fy.id, 
        this.formatDate(fy.startDate), 
        this.formatDate(fy.endDate)
      ));
    });
    
    // Tax year (if specified)
    if (company.taxYear) {
      lines.push(this.formatLine('TAXAR', company.taxYear));
    }
    
    // Currency
    lines.push(this.formatLine('VALUTA', company.currency));
    
    // Chart of accounts type
    lines.push(this.formatLine('KPTYP', company.chartType));
    
    return lines.join('\n');
  }

  /**
   * Format accounts section
   */
  formatAccounts(accounts: SIEAccount[]): string {
    const lines: string[] = [];
    
    // Sort accounts by number for consistent output
    const sortedAccounts = [...accounts].sort((a, b) => a.number - b.number);
    
    for (const account of sortedAccounts) {
      // Account definition
      lines.push(this.formatLine('KONTO', account.number, account.name));
      
      // Account type (T/S/K/I/U)
      lines.push(this.formatLine('KTYP', account.number, account.type));
      
      // SRU code for tax reporting (if present)
      if (account.sru) {
        lines.push(this.formatLine('SRU', account.number, account.sru));
      }
      
      // Unit (if present)
      if (account.unit) {
        lines.push(this.formatLine('ENHET', account.number, account.unit));
      }
      
      // Opening balance (if present)
      if (account.openingBalance !== undefined && account.openingBalance !== 0) {
        lines.push(this.formatLine('IB', 
          0, // Fiscal year ID
          account.number, 
          this.formatAmount(account.openingBalance)
        ));
      }
      
      // Closing balance (if present)
      if (account.closingBalance !== undefined && account.closingBalance !== 0) {
        lines.push(this.formatLine('UB', 
          0, // Fiscal year ID
          account.number, 
          this.formatAmount(account.closingBalance)
        ));
      }
    }
    
    return lines.join('\n');
  }

  /**
   * Format transactions in SIE4 format (alias for formatVouchers)
   */
  formatTransactions(data: SIEData): string {
    return this.formatVouchers(data.vouchers);
  }

  /**
   * Format vouchers (journal entries) section
   */
  formatVouchers(vouchers: SIEVoucher[]): string {
    const lines: string[] = [];
    
    // Sort vouchers by date and series for consistent output
    const sortedVouchers = [...vouchers].sort((a, b) => {
      const dateCompare = a.date.getTime() - b.date.getTime();
      if (dateCompare !== 0) return dateCompare;
      
      const seriesCompare = a.series.localeCompare(b.series);
      if (seriesCompare !== 0) return seriesCompare;
      
      return a.number - b.number;
    });
    
    for (const voucher of sortedVouchers) {
      // Voucher header
      const voucherHeaderParams = [
        voucher.series,
        voucher.number,
        this.formatDate(voucher.date),
        voucher.description
      ];
      
      // Add registration date if different from voucher date
      if (voucher.registrationDate && 
          voucher.registrationDate.getTime() !== voucher.date.getTime()) {
        voucherHeaderParams.push(this.formatDate(voucher.registrationDate));
      }
      
      // Add signature if present
      if (voucher.signature) {
        // Ensure we have registration date before signature
        if (!voucher.registrationDate) {
          voucherHeaderParams.push(this.formatDate(voucher.date));
        }
        voucherHeaderParams.push(voucher.signature);
      }
      
      lines.push(this.formatLine('VER', ...voucherHeaderParams));
      lines.push('{');
      
      // Voucher transactions
      for (const transaction of voucher.transactions) {
        const transactionParams: (string | number)[] = [
          transaction.account,
          '{}', // Empty dimension placeholder for basic implementation
          this.formatAmount(transaction.amount)
        ];
        
        // Add quantity if present
        if (transaction.quantity !== undefined) {
          transactionParams.push(transaction.quantity);
        }
        
        // Add transaction description if different from voucher description
        if (transaction.description && 
            transaction.description !== voucher.description) {
          // Ensure we have quantity field if description is provided
          if (transaction.quantity === undefined) {
            transactionParams.push(''); // Empty quantity
          }
          transactionParams.push(transaction.description);
        }
        
        lines.push(this.formatLine('TRANS', ...transactionParams));
      }
      
      lines.push('}');
    }
    
    return lines.join('\n');
  }

  /**
   * Format dimensions section (cost centers, projects)
   */
  protected override formatDimensions(dimensions: SIEDimension[]): string {
    const lines: string[] = [];
    
    for (const dimension of dimensions) {
      // Dimension definition
      lines.push(this.formatLine('DIM', dimension.number, dimension.name));
      
      // Dimension objects
      for (const object of dimension.objects) {
        lines.push(this.formatLine('OBJEKT', 
          dimension.number, 
          object.id, 
          object.name
        ));
      }
    }
    
    return lines.join('\n');
  }

  /**
   * SIE4-specific validation rules
   */
  protected override validateForVersion(data: SIEData): ValidationError[] {
    const errors: ValidationError[] = [];
    
    // Validate voucher balance (debits must equal credits)
    for (const voucher of data.vouchers) {
      const sum = voucher.transactions.reduce((total, trans) => total + trans.amount, 0);
      
      // Check if voucher balances to zero (within 0.01 tolerance for rounding)
      if (Math.abs(sum) > 0.01) {
        errors.push({
          code: 'UNBALANCED_VOUCHER',
          message: `Voucher ${voucher.series}-${voucher.number} is unbalanced: ${this.formatAmount(sum)}`,
          field: `voucher.${voucher.series}.${voucher.number}`,
          severity: 'error',
          context: { 
            series: voucher.series, 
            number: voucher.number, 
            imbalance: sum 
          }
        });
      }
    }
    
    // Validate account numbers are within BAS ranges
    for (const account of data.accounts) {
      if (account.number < 1000 || account.number > 9999) {
        errors.push({
          code: 'INVALID_ACCOUNT_NUMBER',
          message: `Account number ${account.number} is outside valid BAS range (1000-9999)`,
          field: `account.${account.number}`,
          severity: 'error',
          context: { accountNumber: account.number }
        });
      }
    }
    
    // Validate fiscal year consistency
    const fiscalYears = data.companyInfo.fiscalYears;
    for (let i = 0; i < fiscalYears.length - 1; i++) {
      const current = fiscalYears[i]!;
      const next = fiscalYears[i + 1]!;
      
      if (current.endDate >= next.startDate) {
        errors.push({
          code: 'OVERLAPPING_FISCAL_YEARS',
          message: `Fiscal year ${current.id} overlaps with fiscal year ${next.id}`,
          field: 'companyInfo.fiscalYears',
          severity: 'error',
          context: { 
            fiscalYear1: current.id, 
            fiscalYear2: next.id 
          }
        });
      }
    }
    
    return errors;
  }
}