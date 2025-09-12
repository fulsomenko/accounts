/**
 * SIE Formatter Interface
 * Provides abstraction for formatting SIE data to different versions
 * Follows Open/Closed Principle - open for extension, closed for modification
 */

import { SIEData, SIEVersion, ValidationResult } from '../types/SIETypes.js';

/**
 * Main formatter interface
 * Follows Single Responsibility Principle - only formats SIE data
 */
export interface SIEFormatter {
  /**
   * Format SIE data to string representation
   */
  format(data: SIEData): string;
  
  /**
   * Validate data before formatting
   */
  validate(data: SIEData): ValidationResult;
  
  /**
   * Get the SIE version this formatter handles
   */
  getVersion(): SIEVersion;
  
  /**
   * Get supported features for this version
   */
  getSupportedFeatures(): SIEFormatFeatures;
}

/**
 * Features supported by each SIE format version
 */
export interface SIEFormatFeatures {
  supportsBalances: boolean;
  supportsTransactions: boolean;
  supportsDimensions: boolean;
  supportsObjects: boolean;
  supportsQuantities: boolean;
  maxDimensions: number;
  isXMLFormat: boolean;
}

/**
 * Streaming formatter interface for large files
 * Follows Interface Segregation Principle
 */
export interface SIEStreamingFormatter extends SIEFormatter {
  /**
   * Format SIE data to a stream for memory efficiency
   */
  formatToStream(data: SIEData, writer: WritableStreamDefaultWriter<string>): Promise<void>;
  
  /**
   * Get estimated output size for progress reporting
   */
  estimateOutputSize(data: SIEData): number;
}

/**
 * Base features for different SIE versions
 */
export const SIE_VERSION_FEATURES: Record<SIEVersion, SIEFormatFeatures> = {
  [SIEVersion.TYPE_1]: {
    supportsBalances: true,
    supportsTransactions: false,
    supportsDimensions: false,
    supportsObjects: false,
    supportsQuantities: false,
    maxDimensions: 0,
    isXMLFormat: false
  },
  [SIEVersion.TYPE_2]: {
    supportsBalances: true,
    supportsTransactions: true,
    supportsDimensions: false,
    supportsObjects: false,
    supportsQuantities: false,
    maxDimensions: 0,
    isXMLFormat: false
  },
  [SIEVersion.TYPE_3]: {
    supportsBalances: true,
    supportsTransactions: true,
    supportsDimensions: true,
    supportsObjects: true,
    supportsQuantities: false,
    maxDimensions: 8,
    isXMLFormat: false
  },
  [SIEVersion.TYPE_4]: {
    supportsBalances: true,
    supportsTransactions: true,
    supportsDimensions: true,
    supportsObjects: true,
    supportsQuantities: true,
    maxDimensions: 8,
    isXMLFormat: false
  },
  [SIEVersion.TYPE_5]: {
    supportsBalances: true,
    supportsTransactions: true,
    supportsDimensions: true,
    supportsObjects: true,
    supportsQuantities: true,
    maxDimensions: 99,
    isXMLFormat: true
  }
};