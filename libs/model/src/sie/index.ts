/**
 * SIE Module Public API
 * Swedish Standard Import Export format support
 * 
 * @example
 * ```typescript
 * import { SIEServiceFactory, SIEVersion, SIEEncoding } from '@accounting/model/sie';
 * 
 * const sieService = SIEServiceFactory.createExportService(ledgerService, journalService);
 * 
 * const result = await sieService.export({
 *   version: SIEVersion.TYPE_4,
 *   encoding: SIEEncoding.UTF8,
 *   dateRange: { startDate: new Date('2025-01-01'), endDate: new Date('2025-12-31') },
 *   includeBalances: true,
 *   includeTransactions: true,
 *   includeDimensions: false
 * });
 * 
 * console.log(`Generated SIE file: ${result.fileName}`);
 * console.log(`File size: ${result.size} bytes`);
 * ```
 */

// Main service and factory
export { SIEService } from './services/SIEService.js';
export { 
  AccountingSIERepository,
  type SIECompanyConfig,
  createDefaultCompanyConfig
} from './repositories/AccountingSIERepository.js';

// Service factory for easy setup
export { SIEServiceFactory } from './factories/SIEServiceFactory.js';

// Formatters and factory
export {
  DefaultSIEFormatterFactory,
  sieFormatterFactory,
  createSIEFormatter,
  createFormatterExhaustive
} from './factories/SIEFormatterFactory.js';

export { SIE4Formatter } from './formatters/SIE4Formatter.js';
export { BaseSIEFormatter } from './formatters/BaseSIEFormatter.js';

// Parser
export { SIE4Parser, sie4Parser } from './parsers/SIE4Parser.js';

// Validator
export { BasicSIEValidator } from './services/BasicSIEValidator.js';

// Core interfaces
export type {
  SIEService as ISIEService,
  SIEExporter,
  SIEImporter,
  SIEValidator as ISIEValidator,
  SIEProgressCallback,
  SIEServiceInfo
} from './interfaces/SIEService.js';

export type {
  SIEFormatter,
  SIEFormatFeatures,
  SIEStreamingFormatter
} from './interfaces/SIEFormatter.js';

export type {
  SIEDataRepository,
  CompanyInfoProvider,
  AccountDataProvider,
  TransactionDataProvider,
  DimensionDataProvider
} from './interfaces/SIEDataRepository.js';

export type {
  SIEValidator,
  SIESchemaValidator,
  SIEBusinessValidator,
  ValidationRule,
  CompositeValidator
} from './interfaces/SIEValidator.js';

// Core types and enums
export {
  SIEVersion,
  SIEEncoding,
  AccountType,
  SIEFlag,
  SIECurrency,
  ChartType,
  VOUCHER_SERIES
} from './types/SIEEnums.js';

export type {
  DateRange,
  SIECompanyInfo,
  SIEAddress,
  SIEFiscalYear,
  SIEAccount,
  SIETransaction,
  SIEVoucher,
  SIEDimension,
  SIEDimensionObject,
  SIEData,
  SIEExportOptions,
  SIEExportResult,
  SIEImportResult,
  SIEMetadata,
  ValidationError,
  ValidationResult,
  SIEFile
} from './types/SIETypes.js';

// Branded types for type safety
export {
  OrganizationNumber,
  AccountNumber,
  VoucherNumber,
  SRUCode,
  DimensionNumber,
  ObjectId,
  SIEAmount,
  isOrganizationNumber,
  isAccountNumber,
  isVoucherNumber,
  isSRUCode,
  isDimensionNumber,
  isObjectId,
  isSIEAmount
} from './types/SIEBrandedTypes.js';

// Error types
export {
  SIEError,
  SIEValidationError,
  SIEFormatError,
  SIEDataError,
  SIEConfigurationError,
  SIEOperationError,
  SIEVersionError,
  type Result,
  success,
  failure,
  isSuccess,
  isFailure
} from './types/SIEErrors.js';

// Format features constants
export { SIE_VERSION_FEATURES } from './interfaces/SIEFormatter.js';