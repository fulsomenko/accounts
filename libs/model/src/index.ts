// Payment module
export * from './payment/index.js';

// Expense module
export * from './expense/index.js';

// Income module
export * from './income/index.js';

// VAT module
export * from './vat/index.js';

// Accounting module
export * from './accounting/index.js';

// Compliance module (Swedish accounting requirements)
export * from './compliance/index.js';

// SIE module (Swedish Standard Import Export) - selective exports to avoid conflicts
export { 
  SIEService,
  SIEServiceFactory,
  AccountingSIERepository,
  DefaultSIEFormatterFactory,
  sieFormatterFactory,
  createSIEFormatter,
  SIE4Formatter,
  BaseSIEFormatter,
  BasicSIEValidator,
  SIEVersion,
  SIEEncoding,
  SIEFlag,
  SIECurrency,
  ChartType,
  VOUCHER_SERIES,
  OrganizationNumber,
  AccountNumber,
  VoucherNumber,
  SRUCode,
  DimensionNumber,
  ObjectId,
  SIEAmount,
  SIEError,
  SIEValidationError,
  SIEFormatError,
  SIEDataError,
  SIEConfigurationError,
  SIEOperationError,
  SIEVersionError,
  success,
  failure,
  isSuccess,
  isFailure,
  SIE_VERSION_FEATURES
} from './sie/index.js';

// Re-export SIE types with namespacing to avoid conflicts
export type {
  SIEService as NewSIEService,
  SIEExporter,
  SIEImporter,
  SIEValidator as NewSIEValidator,
  SIEProgressCallback,
  SIEServiceInfo,
  SIEFormatter,
  SIEFormatFeatures,
  SIEStreamingFormatter,
  SIEDataRepository,
  CompanyInfoProvider,
  AccountDataProvider,
  TransactionDataProvider,
  DimensionDataProvider,
  SIEValidator,
  SIESchemaValidator,
  SIEBusinessValidator,
  ValidationRule,
  CompositeValidator,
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
  SIEExportOptions as NewSIEExportOptions,
  SIEExportResult as NewSIEExportResult,
  SIEImportResult,
  SIEMetadata,
  ValidationError,
  ValidationResult,
  SIEFile,
  Result
} from './sie/index.js';