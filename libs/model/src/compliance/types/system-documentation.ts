/**
 * System Documentation Types
 * Types for BFL-required system documentation per Bokföringslagen 5 kap. 11 §
 */

/**
 * Account plan entry for documentation
 */
export interface AccountPlanEntry {
  accountNumber: number;
  accountName: string;
  accountClass: string;
  description?: string;
  isActive: boolean;
  normalBalance: 'debit' | 'credit';
  sruCode?: string;
}

/**
 * Voucher series documentation
 */
export interface VoucherSeriesInfo {
  seriesCode: string;
  description: string;
  usedFor: string[];
  numberingScheme: string;
}

/**
 * Accounting principles documentation
 */
export interface AccountingPrinciples {
  framework: 'K1' | 'K2' | 'K3' | 'IFRS';
  fiscalYearStart: string; // MM-DD format
  fiscalYearEnd: string;   // MM-DD format
  valuationPrinciples: ValuationPrinciple[];
  depreciationMethods: DepreciationMethod[];
  vatRegistered: boolean;
  vatPeriod: 'monthly' | 'quarterly' | 'yearly';
}

/**
 * Valuation principle for assets/liabilities
 */
export interface ValuationPrinciple {
  assetType: string;
  method: string;
  description: string;
}

/**
 * Depreciation method for fixed assets
 */
export interface DepreciationMethod {
  assetCategory: string;
  method: 'straight-line' | 'declining-balance' | 'units-of-production';
  usefulLife: number; // Years
  residualValue?: number;
}

/**
 * System information
 */
export interface SystemInfo {
  name: string;
  version: string;
  vendor?: string;
  installationDate?: Date;
  lastUpdated?: Date;
  modules: SystemModule[];
}

/**
 * System module information
 */
export interface SystemModule {
  name: string;
  version: string;
  description: string;
  isActive: boolean;
}

/**
 * User/operator information
 */
export interface OperatorInfo {
  role: string;
  responsibilities: string[];
  accessLevel: 'read' | 'write' | 'admin';
}

/**
 * Backup and archival procedures
 */
export interface BackupProcedures {
  frequency: 'daily' | 'weekly' | 'monthly';
  retentionPeriod: number; // Years
  storageLocation: string;
  encryptionUsed: boolean;
  verificationProcedure?: string;
}

/**
 * Control procedures
 */
export interface ControlProcedure {
  name: string;
  description: string;
  frequency: string;
  responsible: string;
}

/**
 * Complete system documentation
 * Per Bokföringslagen 5 kap. 11 § - describes how the bookkeeping system works
 */
export interface SystemDocumentation {
  /** Document metadata */
  metadata: {
    version: string;
    generatedAt: Date;
    generatedBy: string;
    lastReviewed?: Date;
    reviewedBy?: string;
  };

  /** Company information */
  company: {
    name: string;
    organizationNumber: string;
    address?: string;
    contactPerson?: string;
  };

  /** System information */
  system: SystemInfo;

  /** Account plan */
  accountPlan: {
    standard: 'BAS' | 'BAS-K' | 'EU-BAS';
    version: string;
    accounts: AccountPlanEntry[];
    customizations?: string[];
  };

  /** Voucher series */
  voucherSeries: VoucherSeriesInfo[];

  /** Accounting principles */
  accountingPrinciples: AccountingPrinciples;

  /** Operators and access */
  operators: OperatorInfo[];

  /** Backup and archival */
  backupProcedures: BackupProcedures;

  /** Control procedures */
  controlProcedures: ControlProcedure[];

  /** Additional notes */
  notes?: string[];
}

/**
 * Account plan documentation (separate from full system docs)
 */
export interface AccountPlanDocumentation {
  standard: 'BAS' | 'BAS-K' | 'EU-BAS';
  version: string;
  generatedAt: Date;
  accounts: AccountPlanEntry[];
  summary: {
    totalAccounts: number;
    activeAccounts: number;
    accountsByClass: Record<string, number>;
  };
}

/**
 * Export format options
 */
export type DocumentationExportFormat = 'markdown' | 'json' | 'pdf' | 'html';

/**
 * Documentation generation options
 */
export interface DocumentationGenerationOptions {
  includeInactiveAccounts: boolean;
  includeEmptyClasses: boolean;
  language: 'sv' | 'en';
  format: DocumentationExportFormat;
}

/**
 * Default documentation generation options
 */
export const DEFAULT_DOCUMENTATION_OPTIONS: DocumentationGenerationOptions = {
  includeInactiveAccounts: false,
  includeEmptyClasses: false,
  language: 'sv',
  format: 'markdown'
};
