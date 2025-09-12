/**
 * Main SIE Service
 * Orchestrates SIE export operations using SOLID principles
 * Follows Dependency Inversion Principle - depends on abstractions
 */

import { 
  SIEService as ISIEService,
  SIEExporter,
  SIEImporter,
  SIEValidator,
  SIEProgressCallback,
  SIEServiceInfo
} from '../interfaces/SIEService.js';

import { SIEDataRepository } from '../interfaces/SIEDataRepository.js';
import { SIEFormatterFactory } from '../factories/SIEFormatterFactory.js';
import { SIEValidator as ISIEValidator } from '../interfaces/SIEValidator.js';

import {
  SIEData,
  SIEFile,
  SIEExportOptions,
  SIEExportResult,
  SIEImportResult,
  ValidationResult,
  SIEMetadata
} from '../types/SIETypes.js';

import { SIEVersion, SIEEncoding, SIEFlag } from '../types/SIEEnums.js';
import { SIEOperationError, SIEValidationError } from '../types/SIEErrors.js';

/**
 * Main SIE service implementation
 * Follows Single Responsibility Principle - orchestrates SIE operations
 */
export class SIEService implements ISIEService {
  
  constructor(
    private dataRepository: SIEDataRepository,
    private formatterFactory: SIEFormatterFactory,
    private validator: ISIEValidator,
    private programName: string = 'Accounting Console',
    private programVersion: string = '1.0.0'
  ) {}

  /**
   * Export accounting data to SIE format
   */
  async export(options: SIEExportOptions): Promise<SIEExportResult> {
    try {
      // Fetch accounting data
      const accountingData = await this.dataRepository.getAccountingData(options.dateRange);
      
      // Build SIE data structure
      const baseSieData = {
        version: options.version,
        encoding: options.encoding,
        flag: SIEFlag.NORMAL,
        generatedDate: new Date(),
        generatedBy: 'console-user',
        program: this.programName,
        programVersion: this.programVersion,
        companyInfo: accountingData.companyInfo,
        accounts: accountingData.accounts,
        vouchers: options.includeTransactions ? accountingData.vouchers : []
      };
      
      // Conditionally add dimensions if they exist and are requested
      const sieData: SIEData = options.includeDimensions && accountingData.dimensions && accountingData.dimensions.length > 0
        ? { ...baseSieData, dimensions: accountingData.dimensions }
        : baseSieData;

      // Validate data
      const validation = this.validator.validate(sieData);
      if (!validation.isValid) {
        throw new SIEValidationError(validation.errors, {
          operation: 'export',
          options
        });
      }

      // Format data
      const formatter = this.formatterFactory.createFormatter(options.version);
      const content = formatter.format(sieData);

      // Generate metadata
      const metadata = this.generateMetadata(sieData);
      
      // Generate filename if not provided
      const fileName = options.fileName || this.generateFileName(options, metadata);
      
      return {
        success: true,
        content,
        fileName,
        size: content.length,
        checksum: this.calculateChecksum(content),
        metadata,
        warnings: validation.warnings.map(w => w.message)
      };

    } catch (error) {
      throw new SIEOperationError(
        `SIE export failed: ${error instanceof Error ? error.message : 'Unknown error'}`,
        'export',
        'formatting',
        { options, originalError: error }
      );
    }
  }

  /**
   * Export with progress reporting
   */
  async exportWithProgress(
    options: SIEExportOptions,
    progressCallback: SIEProgressCallback
  ): Promise<SIEExportResult> {
    try {
      progressCallback('Initializing export', 0);

      // Fetch data with progress
      progressCallback('Fetching company information', 10);
      const companyInfo = await this.dataRepository.getCompanyInfo();
      
      progressCallback('Fetching chart of accounts', 20);
      const accounts = await this.dataRepository.getAccounts();
      
      progressCallback('Fetching journal entries', 40);
      const vouchers = options.includeTransactions ? 
        await this.dataRepository.getJournalEntries(options.dateRange) : [];
      
      progressCallback('Fetching dimensions', 60);
      const dimensions = options.includeDimensions && this.dataRepository.supportsDimensions() ?
        await this.dataRepository.getDimensions() : undefined;

      // Build SIE data
      progressCallback('Building SIE data structure', 70);
      const baseSieData = {
        version: options.version,
        encoding: options.encoding,
        flag: SIEFlag.NORMAL,
        generatedDate: new Date(),
        generatedBy: 'console-user',
        program: this.programName,
        programVersion: this.programVersion,
        companyInfo,
        accounts,
        vouchers
      };
      
      // Conditionally add dimensions if they exist
      const sieData: SIEData = dimensions && dimensions.length > 0
        ? { ...baseSieData, dimensions }
        : baseSieData;

      // Validate
      progressCallback('Validating data', 80);
      const validation = this.validator.validate(sieData);
      if (!validation.isValid) {
        throw new SIEValidationError(validation.errors);
      }

      // Format
      progressCallback('Formatting SIE output', 90);
      const formatter = this.formatterFactory.createFormatter(options.version);
      const content = formatter.format(sieData);

      progressCallback('Finalizing export', 95);
      const metadata = this.generateMetadata(sieData);
      const fileName = options.fileName || this.generateFileName(options, metadata);

      progressCallback('Export complete', 100);

      return {
        success: true,
        content,
        fileName,
        size: content.length,
        checksum: this.calculateChecksum(content),
        metadata,
        warnings: validation.warnings.map(w => w.message)
      };

    } catch (error) {
      progressCallback('Export failed', 0, error instanceof Error ? error.message : 'Unknown error');
      throw error;
    }
  }

  /**
   * Get supported export versions
   */
  getSupportedExportVersions(): number[] {
    return this.formatterFactory.getSupportedVersions();
  }

  /**
   * Import SIE file (placeholder - not implemented yet)
   */
  async import(file: SIEFile): Promise<SIEImportResult> {
    throw new SIEOperationError(
      'SIE import is not yet implemented',
      'import',
      'initialization'
    );
  }

  /**
   * Parse SIE file content (placeholder - not implemented yet)
   */
  async parse(content: string): Promise<SIEData> {
    throw new SIEOperationError(
      'SIE parsing is not yet implemented',
      'import',
      'parsing'
    );
  }

  /**
   * Get supported import versions
   */
  getSupportedImportVersions(): number[] {
    return []; // No import support yet
  }

  /**
   * Validate SIE data
   */
  validate(data: SIEData): ValidationResult {
    return this.validator.validate(data);
  }

  /**
   * Validate SIE file
   */
  validateFile(file: SIEFile): ValidationResult {
    return this.validator.validateFile(file);
  }

  /**
   * Quick validation (structure only)
   */
  quickValidate(data: SIEData): boolean {
    const result = this.validator.validate(data);
    return result.isValid;
  }

  /**
   * Get service information
   */
  getServiceInfo(): SIEServiceInfo {
    return {
      name: 'Accounting SIE Service',
      version: this.programVersion,
      supportedVersions: this.getSupportedExportVersions(),
      features: [
        'SIE Type 4 Export',
        'Swedish BAS Chart of Accounts',
        'Double-entry Validation',
        'Progress Reporting'
      ]
    };
  }

  /**
   * Generate metadata for SIE export
   */
  private generateMetadata(data: SIEData): SIEMetadata {
    const transactions = data.vouchers.flatMap(v => v.transactions);
    
    return {
      version: data.version,
      encoding: data.encoding,
      accountCount: data.accounts.length,
      voucherCount: data.vouchers.length,
      transactionCount: transactions.length,
      dimensionCount: data.dimensions?.length || 0,
      dateRange: this.getDataDateRange(data),
      generatedAt: data.generatedDate,
      generatedBy: data.generatedBy
    };
  }

  /**
   * Get date range from data
   */
  private getDataDateRange(data: SIEData): { startDate: Date; endDate: Date } {
    if (data.vouchers.length === 0) {
      const now = new Date();
      return { startDate: now, endDate: now };
    }

    const dates = data.vouchers.map(v => v.date);
    return {
      startDate: new Date(Math.min(...dates.map(d => d.getTime()))),
      endDate: new Date(Math.max(...dates.map(d => d.getTime())))
    };
  }

  /**
   * Generate appropriate filename for SIE export
   */
  private generateFileName(options: SIEExportOptions, metadata: SIEMetadata): string {
    const company = metadata.generatedBy.replace(/[^a-zA-Z0-9]/g, '');
    const startDate = metadata.dateRange.startDate.toISOString().slice(0, 10);
    const endDate = metadata.dateRange.endDate.toISOString().slice(0, 10);
    const version = `SIE${options.version}`;
    
    return `${company}_${version}_${startDate}_${endDate}.sie`;
  }

  /**
   * Calculate simple checksum for content verification
   */
  private calculateChecksum(content: string): string {
    let hash = 0;
    if (content.length === 0) return '0';
    
    for (let i = 0; i < content.length; i++) {
      const char = content.charCodeAt(i);
      hash = ((hash << 5) - hash) + char;
      hash = hash & hash; // Convert to 32bit integer
    }
    
    return Math.abs(hash).toString(16);
  }
}