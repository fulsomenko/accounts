/**
 * SIE4 Parser
 * Parses SIE Type 4 files for import
 * SIE 4 is the most complete format containing transactions
 */

import {
  SIEData,
  SIEFiscalYear,
  SIEAccount,
  SIEVoucher,
  SIETransaction,
  SIEDimension,
  SIEAddress,
  ValidationError
} from '../types/SIETypes.js';
import {
  SIEVersion,
  SIEEncoding,
  SIEFlag,
  SIECurrency,
  ChartType,
  VoucherSeries
} from '../types/SIEEnums.js';
import {
  OrganizationNumber,
  AccountNumber,
  VoucherNumber,
  SRUCode,
  DimensionNumber,
  ObjectId,
  SIEAmount
} from '../types/SIEBrandedTypes.js';
import { SIEFormatError, SIEError, Result, success, failure } from '../types/SIEErrors.js';

/**
 * Parser state for tracking current position
 */
interface ParserState {
  lineNumber: number;
  currentVoucher: Partial<SIEVoucher> | null;
  inVoucherBlock: boolean;
}

/**
 * SIE 4 Parser
 */
export class SIE4Parser {
  private state: ParserState = {
    lineNumber: 0,
    currentVoucher: null,
    inVoucherBlock: false
  };

  private errors: ValidationError[] = [];
  private warnings: string[] = [];

  /**
   * Parse SIE content to SIEData
   */
  parse(content: string): Result<SIEData, SIEError> {
    this.reset();

    try {
      const lines = this.normalizeContent(content);

      // Initialize data structure
      const data: Partial<SIEData> = {
        version: SIEVersion.TYPE_4,
        encoding: SIEEncoding.PC8,
        accounts: [],
        vouchers: [],
        dimensions: []
      };

      // Parse line by line
      for (const line of lines) {
        this.state.lineNumber++;

        if (!line.trim() || line.trim().startsWith('//')) {
          continue; // Skip empty lines and comments
        }

        this.parseLine(line.trim(), data);
      }

      // Validate required fields
      if (!data.companyInfo) {
        this.errors.push({
          code: 'MISSING_COMPANY_INFO',
          message: 'Missing company information (#FNAMN)',
          severity: 'error'
        });
      }

      if (this.errors.some(e => e.severity === 'error')) {
        return failure(new SIEFormatError(
          `Parse errors: ${this.errors.filter(e => e.severity === 'error').length}`,
          undefined,
          undefined,
          { errors: this.errors }
        ));
      }

      // Set defaults for missing optional fields
      if (!data.generatedDate) {
        data.generatedDate = new Date();
      }
      if (!data.generatedBy) {
        data.generatedBy = 'Unknown';
      }
      if (!data.program) {
        data.program = 'Unknown';
      }
      if (!data.programVersion) {
        data.programVersion = '1.0';
      }
      if (!data.flag) {
        data.flag = SIEFlag.NORMAL;
      }

      return success(data as SIEData, this.warnings);
    } catch (error) {
      return failure(new SIEFormatError(
        error instanceof Error ? error.message : 'Unknown parse error',
        this.state.lineNumber
      ));
    }
  }

  /**
   * Reset parser state
   */
  private reset(): void {
    this.state = {
      lineNumber: 0,
      currentVoucher: null,
      inVoucherBlock: false
    };
    this.errors = [];
    this.warnings = [];
  }

  /**
   * Normalize content (handle different line endings, encoding)
   */
  private normalizeContent(content: string): string[] {
    // Handle different line endings
    const normalized = content.replace(/\r\n/g, '\n').replace(/\r/g, '\n');
    return normalized.split('\n');
  }

  /**
   * Parse a single line
   */
  private parseLine(line: string, data: Partial<SIEData>): void {
    // Check for block markers
    if (line === '{') {
      if (this.state.currentVoucher) {
        this.state.inVoucherBlock = true;
      }
      return;
    }

    if (line === '}') {
      if (this.state.inVoucherBlock && this.state.currentVoucher) {
        // Complete the voucher
        if (this.isValidVoucher(this.state.currentVoucher)) {
          data.vouchers?.push(this.state.currentVoucher as SIEVoucher);
        }
        this.state.currentVoucher = null;
        this.state.inVoucherBlock = false;
      }
      return;
    }

    // Parse label and value
    const match = line.match(/^#(\w+)\s*(.*)?$/);
    if (!match) {
      // Inside a voucher block, might be a TRANS line without #
      if (this.state.inVoucherBlock && line.startsWith('TRANS')) {
        this.parseTransLine(`#${line}`, data);
      }
      return;
    }

    const [, label, rest] = match;
    const value = rest?.trim() || '';

    switch (label?.toUpperCase()) {
      // Header fields
      case 'FLAGGA':
        data.flag = this.parseFlag(value);
        break;
      case 'FORMAT':
        // Format identifier
        break;
      case 'SIETYP':
        data.version = this.parseSIEVersion(value);
        break;
      case 'PROGRAM':
        const programParts = this.parseQuotedStrings(value);
        data.program = programParts[0] ?? 'Unknown';
        data.programVersion = programParts[1] ?? '1.0';
        break;
      case 'GEN':
        data.generatedDate = this.parseDate(value.split(' ')[0] ?? '');
        data.generatedBy = this.parseQuotedStrings(value)[1] || 'Unknown';
        break;

      // Company information
      case 'FNAMN':
        this.initCompanyInfo(data);
        if (data.companyInfo) {
          data.companyInfo.name = this.parseQuotedString(value);
        }
        break;
      case 'ORGNR':
        this.initCompanyInfo(data);
        if (data.companyInfo) {
          data.companyInfo.organizationNumber = value.replace(/[^0-9]/g, '') as OrganizationNumber;
        }
        break;
      case 'ADRESS':
        this.initCompanyInfo(data);
        if (data.companyInfo) {
          data.companyInfo.address = this.parseAddress(value);
        }
        break;
      case 'RAR':
        this.initCompanyInfo(data);
        if (data.companyInfo) {
          const fiscalYear = this.parseFiscalYear(value);
          if (fiscalYear) {
            data.companyInfo.fiscalYears.push(fiscalYear);
          }
        }
        break;
      case 'TAXAR':
        this.initCompanyInfo(data);
        if (data.companyInfo) {
          data.companyInfo.taxYear = parseInt(value, 10);
        }
        break;
      case 'VALUTA':
        this.initCompanyInfo(data);
        if (data.companyInfo) {
          data.companyInfo.currency = value as SIECurrency;
        }
        break;
      case 'KPTYP':
        this.initCompanyInfo(data);
        if (data.companyInfo) {
          data.companyInfo.chartType = value as ChartType;
        }
        break;

      // Accounts
      case 'KONTO':
        const account = this.parseAccount(value);
        if (account) {
          data.accounts?.push(account);
        }
        break;
      case 'SRU':
        this.updateAccountSRU(data.accounts || [], value);
        break;
      case 'IB':
        this.updateAccountOpeningBalance(data.accounts || [], value);
        break;
      case 'UB':
        this.updateAccountClosingBalance(data.accounts || [], value);
        break;

      // Dimensions
      case 'DIM':
        const dimension = this.parseDimension(value);
        if (dimension) {
          data.dimensions?.push(dimension);
        }
        break;
      case 'OBJEKT':
        this.addDimensionObject(data.dimensions || [], value);
        break;

      // Vouchers
      case 'VER':
        // Start of a new voucher
        this.state.currentVoucher = this.parseVoucherHeader(value);
        break;
      case 'TRANS':
        this.parseTransLine(line, data);
        break;

      default:
        // Unknown label - add warning
        this.warnings.push(`Unknown label: ${label} at line ${this.state.lineNumber}`);
    }
  }

  /**
   * Initialize company info if not already done
   */
  private initCompanyInfo(data: Partial<SIEData>): void {
    if (!data.companyInfo) {
      data.companyInfo = {
        organizationNumber: '' as OrganizationNumber,
        name: '',
        fiscalYears: [],
        currency: SIECurrency.SEK,
        chartType: ChartType.BAS2007
      };
    }
  }

  /**
   * Parse quoted strings from SIE format
   */
  private parseQuotedStrings(value: string): string[] {
    const result: string[] = [];
    const regex = /"([^"]*)"/g;
    let match;
    while ((match = regex.exec(value)) !== null) {
      const captured = match[1];
      if (captured !== undefined) {
        result.push(captured);
      }
    }
    return result;
  }

  /**
   * Parse a single quoted string
   */
  private parseQuotedString(value: string): string {
    const match = value.match(/"([^"]*)"/);
    return match?.[1] ?? value;
  }

  /**
   * Parse SIE date format (YYYYMMDD)
   */
  private parseDate(dateStr: string): Date {
    if (dateStr.length !== 8) {
      this.warnings.push(`Invalid date format: ${dateStr} at line ${this.state.lineNumber}`);
      return new Date();
    }

    const year = parseInt(dateStr.substring(0, 4), 10);
    const month = parseInt(dateStr.substring(4, 6), 10) - 1;
    const day = parseInt(dateStr.substring(6, 8), 10);

    return new Date(year, month, day);
  }

  /**
   * Parse SIE flag value
   */
  private parseFlag(value: string): SIEFlag {
    const flagNum = parseInt(value, 10);
    return flagNum === 1 ? SIEFlag.ENCRYPTED : SIEFlag.NORMAL;
  }

  /**
   * Parse SIE version
   */
  private parseSIEVersion(value: string): SIEVersion {
    const versionNum = parseInt(value, 10);
    switch (versionNum) {
      case 1: return SIEVersion.TYPE_1;
      case 2: return SIEVersion.TYPE_2;
      case 3: return SIEVersion.TYPE_3;
      case 4: return SIEVersion.TYPE_4;
      case 5: return SIEVersion.TYPE_5;
      default: return SIEVersion.TYPE_4;
    }
  }

  /**
   * Parse address line
   */
  private parseAddress(value: string): SIEAddress {
    const parts = this.parseQuotedStrings(value);
    const address: SIEAddress = {};

    if (parts[0]) address.contact = parts[0];
    if (parts[1]) address.street = parts[1];
    if (parts[2]) address.postalCode = parts[2];
    if (parts[3]) address.city = parts[3];
    if (parts[4]) address.phone = parts[4];

    return address;
  }

  /**
   * Parse fiscal year definition
   */
  private parseFiscalYear(value: string): SIEFiscalYear | null {
    const parts = value.split(/\s+/);
    if (parts.length < 3) {
      this.warnings.push(`Invalid fiscal year format at line ${this.state.lineNumber}`);
      return null;
    }

    const id = parseInt(parts[0] ?? '0', 10);
    const startDate = this.parseDate(parts[1] ?? '');
    const endDate = this.parseDate(parts[2] ?? '');

    return { id, startDate, endDate };
  }

  /**
   * Parse account definition
   */
  private parseAccount(value: string): SIEAccount | null {
    const parts = value.split(/\s+/);
    if (parts.length < 2) {
      this.warnings.push(`Invalid account format at line ${this.state.lineNumber}`);
      return null;
    }

    const number = parseInt(parts[0] ?? '0', 10) as AccountNumber;
    const nameParts = this.parseQuotedStrings(value);
    const name = nameParts[0] ?? `Account ${number}`;

    // Determine account type from number
    let type = 'unknown';
    if (number >= 1000 && number < 2000) type = 'assets';
    else if (number >= 2000 && number < 3000) type = 'liabilities';
    else if (number >= 3000 && number < 4000) type = 'revenue';
    else if (number >= 4000 && number < 9000) type = 'expenses';

    return {
      number,
      name,
      type: type as any
    };
  }

  /**
   * Update account SRU code
   */
  private updateAccountSRU(accounts: SIEAccount[], value: string): void {
    const parts = value.split(/\s+/);
    if (parts.length < 2) return;

    const accountNumber = parseInt(parts[0] ?? '0', 10);
    const sruCode = parts[1] as SRUCode | undefined;

    const account = accounts.find(a => a.number === accountNumber);
    if (account && sruCode) {
      account.sru = sruCode;
    }
  }

  /**
   * Update account opening balance
   */
  private updateAccountOpeningBalance(accounts: SIEAccount[], value: string): void {
    const parts = value.split(/\s+/);
    if (parts.length < 3) return;

    // Format: yearId accountNumber amount
    const accountNumber = parseInt(parts[1] ?? '0', 10);
    const amount = parseFloat(parts[2] ?? '0') as SIEAmount;

    const account = accounts.find(a => a.number === accountNumber);
    if (account) {
      account.openingBalance = amount;
    }
  }

  /**
   * Update account closing balance
   */
  private updateAccountClosingBalance(accounts: SIEAccount[], value: string): void {
    const parts = value.split(/\s+/);
    if (parts.length < 3) return;

    const accountNumber = parseInt(parts[1] ?? '0', 10);
    const amount = parseFloat(parts[2] ?? '0') as SIEAmount;

    const account = accounts.find(a => a.number === accountNumber);
    if (account) {
      account.closingBalance = amount;
    }
  }

  /**
   * Parse dimension definition
   */
  private parseDimension(value: string): SIEDimension | null {
    const parts = value.split(/\s+/);
    if (parts.length < 2) return null;

    const number = parseInt(parts[0] ?? '0', 10) as DimensionNumber;
    const nameParts = this.parseQuotedStrings(value);
    const name = nameParts[0] ?? `Dimension ${number}`;

    return {
      number,
      name,
      objects: []
    };
  }

  /**
   * Add object to dimension
   */
  private addDimensionObject(dimensions: SIEDimension[], value: string): void {
    const parts = value.split(/\s+/);
    if (parts.length < 3) return;

    const dimNumber = parseInt(parts[0] ?? '0', 10);
    const objId = parts[1] as ObjectId | undefined;
    const nameParts = this.parseQuotedStrings(value);
    const name = nameParts[0] ?? `Object ${objId}`;

    const dimension = dimensions.find(d => d.number === dimNumber);
    if (dimension && objId) {
      dimension.objects.push({ id: objId, name });
    }
  }

  /**
   * Parse voucher header
   */
  private parseVoucherHeader(value: string): Partial<SIEVoucher> {
    const parts = value.split(/\s+/);

    const series = (parts[0] ?? 'A') as VoucherSeries;
    const number = parseInt(parts[1] ?? '0', 10) as VoucherNumber;
    const date = this.parseDate(parts[2] ?? '');
    const descParts = this.parseQuotedStrings(value);
    const description = descParts[0] ?? '';

    return {
      series,
      number,
      date,
      description,
      transactions: []
    };
  }

  /**
   * Parse transaction line
   */
  private parseTransLine(line: string, _data: Partial<SIEData>): void {
    if (!this.state.currentVoucher) {
      this.warnings.push(`TRANS line outside of voucher block at line ${this.state.lineNumber}`);
      return;
    }

    const match = line.match(/#TRANS\s+(\d+)\s+([\d.-]+)(?:\s+(.*))?/);
    if (!match) {
      this.warnings.push(`Invalid TRANS format at line ${this.state.lineNumber}`);
      return;
    }

    const account = parseInt(match[1] ?? '0', 10) as AccountNumber;
    const amount = parseFloat(match[2] ?? '0') as SIEAmount;

    // Parse optional description
    const rest = match[3];
    let description: string | undefined;
    if (rest) {
      const descParts = this.parseQuotedStrings(rest);
      description = descParts[0];
    }

    const transaction: SIETransaction = {
      account,
      amount
    };

    if (description) {
      transaction.description = description;
    }

    this.state.currentVoucher.transactions?.push(transaction);
  }

  /**
   * Check if voucher has required fields
   */
  private isValidVoucher(voucher: Partial<SIEVoucher>): voucher is SIEVoucher {
    return !!(
      voucher.series &&
      voucher.number !== undefined &&
      voucher.date &&
      voucher.description !== undefined &&
      voucher.transactions &&
      voucher.transactions.length > 0
    );
  }

  /**
   * Get parse errors
   */
  getErrors(): ValidationError[] {
    return [...this.errors];
  }

  /**
   * Get parse warnings
   */
  getWarnings(): string[] {
    return [...this.warnings];
  }
}

// Export singleton instance
export const sie4Parser = new SIE4Parser();
