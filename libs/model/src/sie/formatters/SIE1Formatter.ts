/**
 * SIE Type 1 Formatter - Annual Report Data
 * 
 * SIE Type 1 contains:
 * - Chart of accounts with balances
 * - Opening and closing balances
 * - Basic company information
 * - NO individual transactions
 * 
 * Use Case: Tax submissions, simplified exports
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

export class SIE1Formatter extends BaseSIEFormatter {
  /**
   * Override format method to include company and balances for SIE Type 1
   */
  override format(data: SIEData): string {
    try {
      // Validate data first
      const validation = this.validate(data);
      if (!validation.isValid) {
        throw new Error(`Cannot format invalid data: ${validation.errors.length} errors`);
      }

      const sections: string[] = [];
      
      // Header section (always required)
      sections.push(this.formatHeader(data));
      
      // Company information (required for SIE Type 1)
      sections.push(this.formatCompany(data));
      
      // Accounts section (always required)
      sections.push(this.formatAccounts(data.accounts));
      
      // Balances section (important for SIE Type 1)
      const balances = this.formatBalances(data);
      if (balances) {
        sections.push(balances);
      }
      
      // Combine sections
      return this.combineContent(sections);
      
    } catch (error) {
      throw new Error(
        `SIE Type 1 formatting failed: ${error instanceof Error ? error.message : 'Unknown error'}`
      );
    }
  }
  
  /**
   * Get SIE version supported by this formatter
   */
  getVersion(): SIEVersion {
    return SIEVersion.TYPE_1;
  }

  /**
   * Get supported features for SIE Type 1
   */
  getSupportedFeatures(): SIEFormatFeatures {
    return SIE_VERSION_FEATURES[SIEVersion.TYPE_1];
  }

  /**
   * Format header section for SIE Type 1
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
   * Format chart of accounts for SIE Type 1
   */
  formatAccounts(accounts: SIEAccount[]): string {
    const lines: string[] = [];
    
    // Account definitions with balances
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
   * Format company information for SIE Type 1
   */
  formatCompany(data: SIEData): string {
    const lines: string[] = [];
    const company = data.companyInfo;
    
    lines.push(`#ORGNR ${company.organizationNumber}`);
    lines.push(`#FNAMN "${company.name}"`);
    
    if (company.address && company.address.postalCode && company.address.city && company.address.phone) {
      lines.push(`#ADRESS "${company.address.street}" "${company.address.postalCode}" "${company.address.city}" "${company.address.phone}"`);
    }
    
    return lines.join('\n');
  }

  /**
   * Format account balances for SIE Type 1
   */
  formatBalances(data: SIEData): string {
    const lines: string[] = [];
    
    for (const account of data.accounts) {
      // Opening balance (IB = Ingående Balans)
      if (account.openingBalance !== undefined && account.openingBalance !== 0) {
        lines.push(`#IB 0 ${account.number} ${this.formatAmount(account.openingBalance)}`);
      }
      
      // Closing balance (UB = Utgående Balans)  
      if (account.closingBalance !== undefined && account.closingBalance !== 0) {
        lines.push(`#UB 0 ${account.number} ${this.formatAmount(account.closingBalance)}`);
      }
    }
    
    return lines.join('\n');
  }

  /**
   * Format vouchers - Type 1 doesn't include transactions
   */
  formatVouchers(vouchers: SIEVoucher[]): string {
    return ''; // Type 1 has no voucher/transaction data
  }

  /**
   * Type 1 doesn't include dimensions
   */
  protected override formatDimensions(dimensions: SIEDimension[]): string {
    return ''; // Type 1 has no dimension data
  }

  /**
   * SIE Type 1 specific validation rules
   */
  protected override validateForVersion(data: SIEData): ValidationError[] {
    const errors: ValidationError[] = [];
    
    // Validate that we have balance information
    const accountsWithBalances = data.accounts.filter(
      account => account.openingBalance !== undefined || account.closingBalance !== undefined
    );
    
    if (accountsWithBalances.length === 0) {
      errors.push({
        code: 'TYPE1_NO_BALANCES',
        message: 'SIE Type 1 requires at least some accounts to have opening or closing balances',
        field: 'accounts',
        severity: 'warning'
      });
    }
    
    // Validate account structure for annual reporting
    const assetsAccounts = data.accounts.filter(acc => acc.type === 'T').length;
    const liabilityAccounts = data.accounts.filter(acc => acc.type === 'S').length;
    const incomeAccounts = data.accounts.filter(acc => acc.type === 'I').length;
    const expenseAccounts = data.accounts.filter(acc => acc.type === 'U').length;
    
    if (assetsAccounts === 0 || liabilityAccounts === 0) {
      errors.push({
        code: 'TYPE1_INCOMPLETE_CHART',
        message: 'SIE Type 1 should include both assets (T) and liabilities/equity (S) accounts for complete annual reporting',
        field: 'accounts',
        severity: 'warning'
      });
    }
    
    // Validate fiscal year information is present
    if (!data.companyInfo.fiscalYears || data.companyInfo.fiscalYears.length === 0) {
      errors.push({
        code: 'TYPE1_NO_FISCAL_YEAR',
        message: 'SIE Type 1 requires fiscal year information for annual reporting',
        field: 'companyInfo.fiscalYears',
        severity: 'error'
      });
    }
    
    return errors;
  }

  /**
   * Format amount with proper precision for annual report data
   */
  protected override formatAmount(amount: number): string {
    // For annual reports, typically use 2 decimal places but can be rounded to whole numbers
    return Math.round(amount * 100) / 100 === Math.round(amount) 
      ? Math.round(amount).toString()
      : amount.toFixed(2);
  }
}