/**
 * SIE Service Interfaces
 * Main service interfaces for SIE operations
 * Follows Interface Segregation Principle
 */

import { 
  SIEData, 
  SIEFile, 
  SIEExportOptions, 
  SIEExportResult, 
  SIEImportResult,
  ValidationResult 
} from '../types/SIETypes.js';

/**
 * Main SIE service interface
 * Aggregates all SIE operations
 */
export interface SIEService extends SIEExporter, SIEImporter, SIEValidator {
  /**
   * Get service information
   */
  getServiceInfo(): SIEServiceInfo;
}

/**
 * SIE export operations
 * Follows Interface Segregation Principle - only export operations
 */
export interface SIEExporter {
  /**
   * Export accounting data to SIE format
   */
  export(options: SIEExportOptions): Promise<SIEExportResult>;
  
  /**
   * Export with progress reporting
   */
  exportWithProgress(
    options: SIEExportOptions, 
    progressCallback: SIEProgressCallback
  ): Promise<SIEExportResult>;
  
  /**
   * Get supported export versions
   */
  getSupportedExportVersions(): number[];
}

/**
 * SIE import operations
 * Follows Interface Segregation Principle - only import operations
 */
export interface SIEImporter {
  /**
   * Import SIE file to accounting data
   */
  import(file: SIEFile): Promise<SIEImportResult>;
  
  /**
   * Parse SIE file content without importing
   */
  parse(content: string): Promise<SIEData>;
  
  /**
   * Get supported import versions
   */
  getSupportedImportVersions(): number[];
}

/**
 * SIE validation operations
 * Follows Interface Segregation Principle - only validation operations
 */
export interface SIEValidator {
  /**
   * Validate SIE data
   */
  validate(data: SIEData): ValidationResult;
  
  /**
   * Validate SIE file
   */
  validateFile(file: SIEFile): ValidationResult;
  
  /**
   * Quick validation (structure only)
   */
  quickValidate(data: SIEData): boolean;
}

/**
 * Progress reporting callback
 */
export type SIEProgressCallback = (stage: string, percentage: number, message?: string) => void;

/**
 * SIE service information
 */
export interface SIEServiceInfo {
  name: string;
  version: string;
  supportedVersions: number[];
  features: string[];
}