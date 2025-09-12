/**
 * SIE Type 3 Formatter - Object Data
 * 
 * SIE Type 3 contains:
 * - All Type 2 features (chart of accounts, balances, transactions)
 * - Cost centers and projects (dimensions)
 * - Detailed object/dimension tracking
 * - Basic dimension assignments to transactions
 * 
 * Use Case: Advanced cost accounting, project tracking
 */

import { BaseSIEFormatter } from './BaseSIEFormatter.js';
import { 
  SIEData, 
  SIEAccount,
  SIEVoucher, 
  SIEDimension,
  SIETransaction,
  ValidationError 
} from '../types/SIETypes.js';
import { SIEVersion } from '../types/SIEEnums.js';
import { SIE_VERSION_FEATURES, SIEFormatFeatures } from '../interfaces/SIEFormatter.js';

export class SIE3Formatter extends BaseSIEFormatter {
  
  /**
   * Get SIE version supported by this formatter
   */
  getVersion(): SIEVersion {
    return SIEVersion.TYPE_3;
  }

  /**
   * Get supported features for SIE Type 3
   */
  getSupportedFeatures(): SIEFormatFeatures {
    return SIE_VERSION_FEATURES[SIEVersion.TYPE_3];
  }

  /**
   * Format header section for SIE Type 3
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
   * Format chart of accounts for SIE Type 3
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
   * Format vouchers for SIE Type 3 - includes dimensions
   */
  formatVouchers(vouchers: SIEVoucher[]): string {
    return this.formatVouchersWithDimensions(vouchers).join('\n');
  }

  /**
   * Format SIE Type 3 data
   * Includes header, accounts, dimensions, balances, and transactions with object references
   */
  override format(data: SIEData): string {
    const lines: string[] = [];
    
    // Header section
    lines.push(this.formatHeader(data));
    
    // Chart of accounts
    lines.push(this.formatAccounts(data.accounts));
    
    // Dimensions and objects (cost centers, projects)
    if (data.dimensions && data.dimensions.length > 0) {
      lines.push(...this.formatDimensionsWithObjects(data.dimensions));
    }
    
    // Opening balances
    lines.push(...this.formatOpeningBalances(data.accounts));
    
    // Vouchers/Transactions with dimension assignments
    lines.push(...this.formatVouchersWithDimensions(data.vouchers));
    
    // Closing balances
    lines.push(...this.formatClosingBalances(data.accounts));
    
    return lines.join('\n');
  }

  /**
   * Format dimensions with their objects
   * Type 3 includes full dimension and object definitions
   */
  private formatDimensionsWithObjects(dimensions: SIEDimension[]): string[] {
    const lines: string[] = [];
    
    for (const dimension of dimensions) {
      // Dimension definition
      lines.push(this.formatLine('DIM', dimension.number, dimension.name));
      
      // Dimension objects (cost centers, projects, etc.)
      for (const object of dimension.objects) {
        lines.push(this.formatLine('OBJEKT', dimension.number, object.id, object.name));
      }
    }
    
    return lines;
  }

  /**
   * Format vouchers with dimension assignments
   * Type 3 includes object/dimension tracking in transactions
   */
  private formatVouchersWithDimensions(vouchers: SIEVoucher[]): string[] {
    const lines: string[] = [];
    
    for (const voucher of vouchers) {
      // Voucher header
      const voucherDate = this.formatDate(voucher.date);
      lines.push(this.formatLine('VER', voucher.series, voucher.number, voucherDate, voucher.description));
      
      lines.push('{'); // Start voucher block
      
      // Transactions with object/dimension assignments
      for (const transaction of voucher.transactions) {
        const transactionLine = this.formatTransactionWithDimensions(
          transaction,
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
   * Format transaction line with dimension assignments for Type 3
   */
  private formatTransactionWithDimensions(
    transaction: SIETransaction,
    date: string,
    description: string
  ): string {
    const parts = [
      '#TRANS',
      transaction.account.toString()
    ];
    
    // Object specification - include dimension assignments if available
    if (transaction.dimensions && Object.keys(transaction.dimensions).length > 0) {
      // Format as {dim1 obj1 dim2 obj2}
      const dimPairs = Object.entries(transaction.dimensions)
        .map(([dimNum, objId]) => `${dimNum} ${objId}`)
        .join(' ');
      parts.push(`{${dimPairs}}`);
    } else {
      parts.push('{}'); // Empty object specification
    }
    
    // Amount, date, description
    parts.push(this.formatAmount(transaction.amount));
    parts.push(date);
    parts.push(`"${this.escapeString(description)}"`);
    
    // Optional quantity for Type 3
    if (transaction.quantity !== undefined) {
      parts.push(transaction.quantity.toString());
    }
    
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
   * Override the base dimensions formatter to use the enhanced version
   */
  protected override formatDimensions(dimensions: SIEDimension[]): string {
    return this.formatDimensionsWithObjects(dimensions).join('\n');
  }

  /**
   * SIE Type 3 specific validation rules
   */
  protected override validateForVersion(data: SIEData): ValidationError[] {
    const errors: ValidationError[] = [];
    
    // Validate dimension structure if dimensions are present
    if (data.dimensions && data.dimensions.length > 0) {
      for (const dimension of data.dimensions) {
        if (dimension.objects.length === 0) {
          errors.push({
            code: 'TYPE3_EMPTY_DIMENSION',
            message: `Dimension ${dimension.number} (${dimension.name}) has no objects defined`,
            field: `dimensions.${dimension.number}`,
            severity: 'warning'
          });
        }
        
        // Validate object IDs are unique within dimension
        const objectIds = dimension.objects.map(obj => obj.id);
        const uniqueIds = new Set(objectIds);
        if (objectIds.length !== uniqueIds.size) {
          errors.push({
            code: 'TYPE3_DUPLICATE_OBJECT_IDS',
            message: `Dimension ${dimension.number} has duplicate object IDs`,
            field: `dimensions.${dimension.number}.objects`,
            severity: 'error'
          });
        }
      }
    }
    
    // Validate dimension references in transactions
    if (data.dimensions && data.vouchers) {
      const validDimensions = new Set(data.dimensions.map(d => Number(d.number)));
      const validObjects = new Map<number, Set<string>>();
      
      // Build lookup of valid objects per dimension
      for (const dimension of data.dimensions) {
        validObjects.set(Number(dimension.number), new Set(dimension.objects.map(obj => obj.id)));
      }
      
      // Check transaction dimension references
      for (const voucher of data.vouchers) {
        for (const transaction of voucher.transactions) {
          if (transaction.dimensions) {
            for (const [dimNumStr, objId] of Object.entries(transaction.dimensions)) {
              const dimNum = parseInt(dimNumStr);
              
              // Check if dimension exists
              if (!validDimensions.has(dimNum)) {
                errors.push({
                  code: 'TYPE3_INVALID_DIMENSION_REFERENCE',
                  message: `Transaction references undefined dimension ${dimNum}`,
                  field: `voucher.${voucher.series}${voucher.number}.transaction.${transaction.account}`,
                  severity: 'error'
                });
              }
              
              // Check if object exists within dimension
              const validObjectsForDim = validObjects.get(dimNum);
              if (validObjectsForDim && !validObjectsForDim.has(objId)) {
                errors.push({
                  code: 'TYPE3_INVALID_OBJECT_REFERENCE',
                  message: `Transaction references undefined object ${objId} in dimension ${dimNum}`,
                  field: `voucher.${voucher.series}${voucher.number}.transaction.${transaction.account}`,
                  severity: 'error'
                });
              }
            }
          }
        }
      }
    }
    
    // Validate voucher balance including dimension assignments
    for (const voucher of data.vouchers) {
      const sum = voucher.transactions.reduce((total, trans) => total + trans.amount, 0);
      
      if (Math.abs(sum) > 0.01) {
        errors.push({
          code: 'TYPE3_UNBALANCED_VOUCHER',
          message: `Voucher ${voucher.series}${voucher.number} does not balance (sum: ${sum})`,
          field: `voucher.${voucher.series}${voucher.number}`,
          severity: 'error'
        });
      }
    }
    
    return errors;
  }

  /**
   * Format amount for Type 3 (standard precision)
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