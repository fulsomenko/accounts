// Compliance module barrel exports
// Swedish accounting compliance enforcement

// Errors
export {
  ComplianceError,
  ImmutabilityViolationError,
  RetentionViolationError,
  PeriodLockError,
  FiscalYearError,
  SystemDocumentationError,
  TimelinessError,
  CapitalMonitoringError,
  isComplianceError,
  isImmutabilityViolationError,
  isRetentionViolationError,
  isPeriodLockError
} from './errors/ComplianceErrors.js';

// Retention Policy
export {
  RetentionPolicyService,
  retentionPolicyService
} from './services/retention-policy-service.js';

export type {
  RetainableRecord,
  RetainableRecordType,
  RetentionValidationResult,
  RetentionPolicyConfig,
  FiscalYearInfo
} from './types/retention-policy.js';

export {
  SWEDISH_RETENTION_YEARS,
  DEFAULT_RETENTION_CONFIG
} from './types/retention-policy.js';

// System Documentation
export {
  SystemDocumentationService,
  systemDocumentationService
} from './services/system-documentation-service.js';

export type {
  SystemDocumentation,
  AccountPlanDocumentation,
  AccountPlanEntry,
  VoucherSeriesInfo,
  AccountingPrinciples,
  ValuationPrinciple,
  DepreciationMethod,
  SystemInfo,
  SystemModule,
  OperatorInfo,
  BackupProcedures,
  ControlProcedure,
  DocumentationExportFormat,
  DocumentationGenerationOptions
} from './types/system-documentation.js';

export { DEFAULT_DOCUMENTATION_OPTIONS } from './types/system-documentation.js';
