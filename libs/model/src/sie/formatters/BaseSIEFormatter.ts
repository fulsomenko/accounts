/**
 * Base SIE Formatter
 * Abstract base class implementing the Template Method pattern
 * Follows Open/Closed Principle - open for extension, closed for modification
 */

import { SIEFormatter, SIEFormatFeatures } from '../interfaces/SIEFormatter.js';
import { 
  SIEData, 
  SIEVersion, 
  ValidationResult, 
  ValidationError,
  SIECompanyInfo,
  SIEAccount,
  SIEVoucher 
} from '../types/SIETypes.js';
import { SIEFormatError } from '../types/SIEErrors.js';

/**
 * Abstract base formatter implementing common functionality
 * Template Method Pattern - defines algorithm structure, subclasses fill in details
 */
export abstract class BaseSIEFormatter implements SIEFormatter {
  /**
   * Template method - defines the overall formatting algorithm
   * Follows Open/Closed Principle - algorithm is fixed, but steps can be extended
   */
  format(data: SIEData): string {
    try {
      // Validate data first
      const validation = this.validate(data);
      if (!validation.isValid) {
        throw new SIEFormatError(
          `Cannot format invalid data: ${validation.errors.length} errors`,
          undefined,
          undefined,
          { errors: validation.errors }
        );
      }

      // Build SIE content using template method
      const sections: string[] = [];
      
      // Header section (always required)
      sections.push(this.formatHeader(data));
      
      // Accounts section (always required)
      sections.push(this.formatAccounts(data.accounts));
      
      // Optional sections based on version capabilities
      const features = this.getSupportedFeatures();
      
      if (features.supportsTransactions && data.vouchers.length > 0) {
        sections.push(this.formatVouchers(data.vouchers));
      }
      
      if (features.supportsDimensions && data.dimensions && data.dimensions.length > 0) {
        sections.push(this.formatDimensions(data.dimensions));
      }
      
      // Combine sections
      return this.combineContent(sections);
      
    } catch (error) {
      if (error instanceof SIEFormatError) {
        throw error;
      }
      throw new SIEFormatError(
        `Formatting failed: ${error instanceof Error ? error.message : 'Unknown error'}`,
        undefined,
        undefined,
        { originalError: error }
      );
    }
  }

  /**
   * Basic validation - can be overridden by subclasses
   */
  validate(data: SIEData): ValidationResult {
    const errors: ValidationError[] = [];
    
    // Basic structure validation
    if (!data.companyInfo) {
      errors.push({
        code: 'MISSING_COMPANY_INFO',
        message: 'Company information is required',
        severity: 'error'
      });
    }
    
    if (!data.accounts || data.accounts.length === 0) {
      errors.push({
        code: 'MISSING_ACCOUNTS',
        message: 'At least one account is required',
        severity: 'error'
      });
    }
    
    // Version-specific validation
    const versionErrors = this.validateForVersion(data);
    errors.push(...versionErrors);
    
    return {
      isValid: errors.filter(e => e.severity === 'error').length === 0,
      errors: errors.filter(e => e.severity === 'error'),
      warnings: errors.filter(e => e.severity === 'warning')
    };
  }

  /**
   * Abstract methods that subclasses must implement
   */
  abstract getVersion(): SIEVersion;
  abstract getSupportedFeatures(): SIEFormatFeatures;
  abstract formatHeader(data: SIEData): string;
  abstract formatAccounts(accounts: SIEAccount[]): string;
  abstract formatVouchers(vouchers: SIEVoucher[]): string;
  
  /**
   * Optional methods that subclasses can override
   */
  protected formatDimensions(dimensions: any[]): string {
    // Default implementation - override in subclasses that support dimensions
    return '';
  }
  
  protected validateForVersion(data: SIEData): ValidationError[] {
    // Default implementation - override in subclasses for version-specific rules
    return [];
  }

  /**
   * Common utility methods
   */
  protected combineContent(sections: string[]): string {
    return sections
      .filter(section => section && section.trim().length > 0)
      .join('\n');
  }
  
  protected formatDate(date: Date): string {
    const year = date.getFullYear();
    const month = String(date.getMonth() + 1).padStart(2, '0');
    const day = String(date.getDate()).padStart(2, '0');
    return `${year}${month}${day}`;
  }
  
  protected formatAmount(amount: number): string {
    // SIE format uses 2 decimal places, no thousands separators
    return amount.toFixed(2);
  }
  
  protected escapeString(str: string): string {
    // Escape quotes and special characters for SIE format
    return `"${str.replace(/"/g, '""')}"`;
  }
  
  protected formatLine(tag: string, ...values: (string | number | undefined)[]): string {
    const filteredValues = values.filter(v => v !== undefined);
    const formattedValues = filteredValues.map(v => {
      if (typeof v === 'string') {
        // Check if string needs quoting (contains spaces or special chars)
        if (v.includes(' ') || v.includes('\t') || v.includes('\n')) {
          return this.escapeString(v);
        }
        return v;
      }
      return String(v);
    });
    
    return `#${tag} ${formattedValues.join(' ')}`;
  }
}