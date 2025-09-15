/**
 * Basic SIE Validator
 * Provides basic validation for SIE data
 * Follows Single Responsibility Principle - only validates
 */

import { 
  SIEValidator,
  SIESchemaValidator,
  SIEBusinessValidator
} from '../interfaces/SIEValidator.js';

import {
  SIEData,
  SIEFile,
  ValidationResult,
  ValidationError
} from '../types/SIETypes.js';

import { SIEVersion } from '../types/SIEEnums.js';

/**
 * Basic validator implementation
 * Combines schema and business validation
 */
export class BasicSIEValidator implements SIEValidator, SIESchemaValidator, SIEBusinessValidator {
  
  /**
   * Validate SIE data structure and business rules
   */
  validate(data: SIEData): ValidationResult {
    const errors: ValidationError[] = [];
    
    // Schema validation
    errors.push(...this.validateStructure(data).errors);
    
    // Business rules validation
    errors.push(...this.validateBusinessRules(data).errors);
    
    return {
      isValid: errors.filter(e => e.severity === 'error').length === 0,
      errors: errors.filter(e => e.severity === 'error'),
      warnings: errors.filter(e => e.severity === 'warning')
    };
  }

  /**
   * Validate SIE file content
   */
  validateFile(file: SIEFile): ValidationResult {
    const errors: ValidationError[] = [];
    
    // Basic file validation
    if (!file.content || file.content.trim().length === 0) {
      errors.push({
        code: 'EMPTY_FILE',
        message: 'SIE file content is empty',
        severity: 'error',
        context: { fileName: file.fileName }
      });
    }
    
    if (file.size === 0) {
      errors.push({
        code: 'ZERO_SIZE_FILE',
        message: 'SIE file has zero size',
        severity: 'error',
        context: { fileName: file.fileName }
      });
    }
    
    // Check for basic SIE format markers
    if (file.content && !file.content.includes('#FLAGGA')) {
      errors.push({
        code: 'INVALID_SIE_FORMAT',
        message: 'File does not appear to be a valid SIE format (missing #FLAGGA)',
        severity: 'error',
        context: { fileName: file.fileName }
      });
    }
    
    return {
      isValid: errors.filter(e => e.severity === 'error').length === 0,
      errors: errors.filter(e => e.severity === 'error'),
      warnings: errors.filter(e => e.severity === 'warning')
    };
  }

  /**
   * Get validation rules applied by this validator
   */
  getValidationRules(): string[] {
    return [
      'Required fields validation',
      'Data type validation',
      'Account number range validation (BAS)',
      'Voucher balance validation',
      'Fiscal year consistency validation',
      'Organization number format validation'
    ];
  }

  /**
   * Validate data structure only
   */
  validateStructure(data: SIEData): ValidationResult {
    const errors: ValidationError[] = [];
    
    errors.push(...this.validateRequiredFields(data));
    errors.push(...this.validateDataTypes(data));
    
    return {
      isValid: errors.filter(e => e.severity === 'error').length === 0,
      errors: errors.filter(e => e.severity === 'error'),
      warnings: errors.filter(e => e.severity === 'warning')
    };
  }

  /**
   * Validate required fields
   */
  validateRequiredFields(data: SIEData): ValidationError[] {
    const errors: ValidationError[] = [];
    
    // Required top-level fields
    if (!data.version) {
      errors.push({
        code: 'MISSING_VERSION',
        message: 'SIE version is required',
        field: 'version',
        severity: 'error'
      });
    }
    
    if (!data.encoding) {
      errors.push({
        code: 'MISSING_ENCODING',
        message: 'SIE encoding is required',
        field: 'encoding',
        severity: 'error'
      });
    }
    
    if (!data.companyInfo) {
      errors.push({
        code: 'MISSING_COMPANY_INFO',
        message: 'Company information is required',
        field: 'companyInfo',
        severity: 'error'
      });
      return errors; // Can't validate further without company info
    }
    
    // Required company fields
    if (!data.companyInfo.organizationNumber) {
      errors.push({
        code: 'MISSING_ORG_NUMBER',
        message: 'Organization number is required',
        field: 'companyInfo.organizationNumber',
        severity: 'error'
      });
    }
    
    if (!data.companyInfo.name) {
      errors.push({
        code: 'MISSING_COMPANY_NAME',
        message: 'Company name is required',
        field: 'companyInfo.name',
        severity: 'error'
      });
    }
    
    if (!data.companyInfo.fiscalYears || data.companyInfo.fiscalYears.length === 0) {
      errors.push({
        code: 'MISSING_FISCAL_YEARS',
        message: 'At least one fiscal year is required',
        field: 'companyInfo.fiscalYears',
        severity: 'error'
      });
    }
    
    // Accounts validation
    if (!data.accounts || data.accounts.length === 0) {
      errors.push({
        code: 'MISSING_ACCOUNTS',
        message: 'At least one account is required',
        field: 'accounts',
        severity: 'error'
      });
    }
    
    return errors;
  }

  /**
   * Validate data types
   */
  validateDataTypes(data: SIEData): ValidationError[] {
    const errors: ValidationError[] = [];
    
    // Validate SIE version
    if (data.version && !Object.values(SIEVersion).includes(data.version)) {
      errors.push({
        code: 'INVALID_VERSION',
        message: `Invalid SIE version: ${data.version}`,
        field: 'version',
        severity: 'error',
        context: { version: data.version }
      });
    }
    
    // Validate dates
    if (data.generatedDate && !(data.generatedDate instanceof Date)) {
      errors.push({
        code: 'INVALID_GENERATED_DATE',
        message: 'Generated date must be a Date object',
        field: 'generatedDate',
        severity: 'error'
      });
    }
    
    // Validate accounts
    if (data.accounts) {
      data.accounts.forEach((account, index) => {
        if (typeof account.number !== 'number') {
          errors.push({
            code: 'INVALID_ACCOUNT_NUMBER_TYPE',
            message: `Account number must be a number at index ${index}`,
            field: `accounts[${index}].number`,
            severity: 'error',
            context: { index, account }
          });
        }
        
        if (typeof account.name !== 'string' || account.name.length === 0) {
          errors.push({
            code: 'INVALID_ACCOUNT_NAME',
            message: `Account name must be a non-empty string at index ${index}`,
            field: `accounts[${index}].name`,
            severity: 'error',
            context: { index, account }
          });
        }
      });
    }
    
    return errors;
  }

  /**
   * Validate accounting business rules
   */
  validateBusinessRules(data: SIEData): ValidationResult {
    const errors: ValidationError[] = [];
    
    errors.push(...this.validateAccountNumbers(data));
    errors.push(...this.validateVoucherBalances(data));
    errors.push(...this.validateFiscalYears(data));
    
    return {
      isValid: errors.filter(e => e.severity === 'error').length === 0,
      errors: errors.filter(e => e.severity === 'error'),
      warnings: errors.filter(e => e.severity === 'warning')
    };
  }

  /**
   * Validate account number ranges (BAS compliance)
   */
  validateAccountNumbers(data: SIEData): ValidationError[] {
    const errors: ValidationError[] = [];
    
    if (!data.accounts) return errors;
    
    for (const account of data.accounts) {
      // BAS account numbers should be 4 digits (1000-9999)
      if (account.number < 1000 || account.number > 9999) {
        errors.push({
          code: 'INVALID_ACCOUNT_RANGE',
          message: `Account ${account.number} is outside valid BAS range (1000-9999)`,
          field: `account.${account.number}`,
          severity: 'error',
          context: { accountNumber: account.number, accountName: account.name }
        });
      }
      
      // Check account type consistency with number range
      const expectedType = this.getExpectedAccountType(account.number);
      if (account.type !== expectedType) {
        errors.push({
          code: 'INCONSISTENT_ACCOUNT_TYPE',
          message: `Account ${account.number} has type ${account.type} but should be ${expectedType} based on BAS ranges`,
          field: `account.${account.number}.type`,
          severity: 'warning',
          context: { 
            accountNumber: account.number, 
            actualType: account.type, 
            expectedType 
          }
        });
      }
    }
    
    return errors;
  }

  /**
   * Validate voucher balance (debits = credits)
   */
  validateVoucherBalances(data: SIEData): ValidationError[] {
    const errors: ValidationError[] = [];
    
    if (!data.vouchers) return errors;
    
    for (const voucher of data.vouchers) {
      const sum = voucher.transactions.reduce((total, trans) => total + trans.amount, 0);
      
      // Check if voucher balances to zero (within 0.01 tolerance for rounding)
      // Round to avoid floating point precision issues
      const roundedSum = Math.round(sum * 100) / 100;
      if (Math.abs(roundedSum) > 0.01) {
        errors.push({
          code: 'UNBALANCED_VOUCHER',
          message: `Voucher ${voucher.series}-${voucher.number} is unbalanced by ${sum.toFixed(2)}`,
          field: `voucher.${voucher.series}.${voucher.number}`,
          severity: 'error',
          context: { 
            series: voucher.series, 
            number: voucher.number, 
            imbalance: sum,
            transactionCount: voucher.transactions.length
          }
        });
      }
    }
    
    return errors;
  }

  /**
   * Validate fiscal year consistency
   */
  validateFiscalYears(data: SIEData): ValidationError[] {
    const errors: ValidationError[] = [];
    
    if (!data.companyInfo?.fiscalYears) return errors;
    
    const fiscalYears = data.companyInfo.fiscalYears;
    
    // Sort by start date for validation
    const sortedYears = [...fiscalYears].sort((a, b) => a.startDate.getTime() - b.startDate.getTime());
    
    for (let i = 0; i < sortedYears.length - 1; i++) {
      const current = sortedYears[i]!;
      const next = sortedYears[i + 1]!;
      
      // Check for overlapping fiscal years
      if (current.endDate >= next.startDate) {
        errors.push({
          code: 'OVERLAPPING_FISCAL_YEARS',
          message: `Fiscal year ${current.id} (${current.startDate.toISOString().slice(0, 10)} - ${current.endDate.toISOString().slice(0, 10)}) overlaps with fiscal year ${next.id} (${next.startDate.toISOString().slice(0, 10)} - ${next.endDate.toISOString().slice(0, 10)})`,
          field: 'companyInfo.fiscalYears',
          severity: 'error',
          context: { 
            fiscalYear1: current,
            fiscalYear2: next
          }
        });
      }
      
      // Check for gaps between fiscal years (warning only)
      const dayAfterCurrent = new Date(current.endDate);
      dayAfterCurrent.setDate(dayAfterCurrent.getDate() + 1);
      
      if (dayAfterCurrent < next.startDate) {
        errors.push({
          code: 'GAP_BETWEEN_FISCAL_YEARS',
          message: `Gap between fiscal year ${current.id} and ${next.id}`,
          field: 'companyInfo.fiscalYears',
          severity: 'warning',
          context: { 
            fiscalYear1: current,
            fiscalYear2: next,
            gapDays: Math.ceil((next.startDate.getTime() - dayAfterCurrent.getTime()) / (24 * 60 * 60 * 1000))
          }
        });
      }
    }
    
    return errors;
  }

  /**
   * Get expected account type based on BAS number ranges
   */
  private getExpectedAccountType(accountNumber: number): string {
    if (accountNumber >= 1000 && accountNumber <= 1999) {
      return 'T'; // Tillgång (Asset)
    } else if (accountNumber >= 2000 && accountNumber <= 2999) {
      return 'S'; // Skuld (Liability) or 'K' (Kapital/Equity)
    } else if (accountNumber >= 3000 && accountNumber <= 3999) {
      return 'I'; // Intäkt (Revenue)
    } else if (accountNumber >= 4000 && accountNumber <= 8999) {
      return 'U'; // Utgift (Expense)
    } else {
      return 'U'; // Default to expense for non-standard ranges
    }
  }
}