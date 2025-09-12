/**
 * Core SIE Data Types
 * Type definitions for Swedish Standard Import Export format
 */

import { 
  SIEVersion, 
  SIEEncoding, 
  AccountType, 
  SIEFlag, 
  SIECurrency, 
  ChartType,
  VoucherSeries 
} from './SIEEnums.js';

// Re-export enums for convenience
export { 
  SIEVersion, 
  SIEEncoding, 
  AccountType, 
  SIEFlag, 
  SIECurrency, 
  ChartType,
  VoucherSeries 
};

import {
  OrganizationNumber,
  AccountNumber,
  VoucherNumber,
  SRUCode,
  DimensionNumber,
  ObjectId,
  SIEAmount
} from './SIEBrandedTypes.js';

/**
 * Date range for SIE exports
 */
export interface DateRange {
  startDate: Date;
  endDate: Date;
}

/**
 * Company/Organization Information
 */
export interface SIECompanyInfo {
  organizationNumber: OrganizationNumber;
  name: string;
  address?: SIEAddress;
  fiscalYears: SIEFiscalYear[];
  currency: SIECurrency;
  chartType: ChartType;
  taxYear?: number;
}

/**
 * Company Address Information
 */
export interface SIEAddress {
  contact?: string;
  street?: string;
  postalCode?: string;
  city?: string;
  phone?: string;
}

/**
 * Fiscal Year Definition
 */
export interface SIEFiscalYear {
  id: number;
  startDate: Date;
  endDate: Date;
  locked?: boolean;
}

/**
 * SIE Account Definition
 */
export interface SIEAccount {
  number: AccountNumber;
  name: string;
  type: AccountType;
  unit?: string;
  sru?: SRUCode;
  openingBalance?: SIEAmount;
  closingBalance?: SIEAmount;
}

/**
 * SIE Transaction (within a voucher)
 */
export interface SIETransaction {
  account: AccountNumber;
  amount: SIEAmount;
  quantity?: number;
  description?: string;
  dimensions?: Record<DimensionNumber, ObjectId>;
}

/**
 * SIE Voucher (Journal Entry)
 */
export interface SIEVoucher {
  series: VoucherSeries;
  number: VoucherNumber;
  date: Date;
  description: string;
  transactions: SIETransaction[];
  registrationDate?: Date;
  signature?: string;
}

/**
 * SIE Dimension (Cost Center, Project, etc.)
 */
export interface SIEDimension {
  number: DimensionNumber;
  name: string;
  objects: SIEDimensionObject[];
}

/**
 * SIE Dimension Object
 */
export interface SIEDimensionObject {
  id: ObjectId;
  name: string;
}

/**
 * Complete SIE File Data
 */
export interface SIEData {
  version: SIEVersion;
  encoding: SIEEncoding;
  flag: SIEFlag;
  generatedDate: Date;
  generatedBy: string;
  program: string;
  programVersion: string;
  companyInfo: SIECompanyInfo;
  accounts: SIEAccount[];
  vouchers: SIEVoucher[];
  dimensions?: SIEDimension[];
}

/**
 * SIE Export Options
 */
export interface SIEExportOptions {
  version: SIEVersion;
  encoding: SIEEncoding;
  dateRange: DateRange;
  includeBalances: boolean;
  includeTransactions: boolean;
  includeDimensions: boolean;
  compressOutput?: boolean;
  fileName?: string;
}

/**
 * SIE Export Result
 */
export interface SIEExportResult {
  success: boolean;
  content: string;
  fileName: string;
  size: number;
  checksum: string;
  metadata: SIEMetadata;
  warnings: string[];
}

/**
 * SIE Import Result
 */
export interface SIEImportResult {
  success: boolean;
  version: SIEVersion;
  encoding: SIEEncoding;
  data: SIEData;
  errors: ValidationError[];
  warnings: string[];
}

/**
 * SIE File Metadata
 */
export interface SIEMetadata {
  version: SIEVersion;
  encoding: SIEEncoding;
  accountCount: number;
  voucherCount: number;
  transactionCount: number;
  dimensionCount: number;
  dateRange: DateRange;
  generatedAt: Date;
  generatedBy: string;
}

/**
 * Validation Error
 */
export interface ValidationError {
  code: string;
  message: string;
  field?: string;
  lineNumber?: number;
  severity: 'error' | 'warning';
  context?: Record<string, any>;
}

/**
 * Validation Result
 */
export interface ValidationResult {
  isValid: boolean;
  errors: ValidationError[];
  warnings: ValidationError[];
}

/**
 * SIE File Reference
 */
export interface SIEFile {
  content: string;
  fileName: string;
  size: number;
  encoding?: SIEEncoding;
}