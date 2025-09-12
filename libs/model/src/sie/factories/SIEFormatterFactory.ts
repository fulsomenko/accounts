/**
 * SIE Formatter Factory
 * Creates appropriate formatter instances based on SIE version
 * Follows Factory Pattern and Open/Closed Principle
 */

import { SIEFormatter } from '../interfaces/SIEFormatter.js';
import { SIEVersion } from '../types/SIEEnums.js';
import { SIEVersionError } from '../types/SIEErrors.js';
import { SIE1Formatter } from '../formatters/SIE1Formatter.js';
import { SIE2Formatter } from '../formatters/SIE2Formatter.js';
import { SIE3Formatter } from '../formatters/SIE3Formatter.js';
import { SIE4Formatter } from '../formatters/SIE4Formatter.js';

/**
 * Factory interface for creating SIE formatters
 */
export interface SIEFormatterFactory {
  /**
   * Create formatter for specified SIE version
   */
  createFormatter(version: SIEVersion): SIEFormatter;
  
  /**
   * Get supported SIE versions
   */
  getSupportedVersions(): SIEVersion[];
  
  /**
   * Check if version is supported
   */
  isVersionSupported(version: SIEVersion): boolean;
}

/**
 * Default implementation of SIE formatter factory
 * Follows Open/Closed Principle - can be extended with new formatters
 */
export class DefaultSIEFormatterFactory implements SIEFormatterFactory {
  private readonly formatters = new Map<SIEVersion, () => SIEFormatter>();
  
  constructor() {
    this.registerFormatters();
  }
  
  /**
   * Register all available formatters
   * Add new formatters here as they are implemented
   */
  private registerFormatters(): void {
    // SIE Type 1 - Annual Report Data
    this.formatters.set(SIEVersion.TYPE_1, () => new SIE1Formatter());
    
    // SIE Type 2 - Periodic Data
    this.formatters.set(SIEVersion.TYPE_2, () => new SIE2Formatter());
    
    // SIE Type 3 - Object Data
    this.formatters.set(SIEVersion.TYPE_3, () => new SIE3Formatter());
    
    // SIE Type 4 - Transaction Data (most common format)
    this.formatters.set(SIEVersion.TYPE_4, () => new SIE4Formatter());
    
    // TODO: Add SIE Type 5 when implemented
    // this.formatters.set(SIEVersion.TYPE_5, () => new SIE5XMLFormatter());
  }
  
  /**
   * Create formatter instance for specified version
   */
  createFormatter(version: SIEVersion): SIEFormatter {
    const formatterFactory = this.formatters.get(version);
    
    if (!formatterFactory) {
      throw new SIEVersionError(
        `SIE version ${version} is not supported`,
        version,
        this.getSupportedVersions(),
        { availableVersions: Array.from(this.formatters.keys()) }
      );
    }
    
    return formatterFactory();
  }
  
  /**
   * Get all supported SIE versions
   */
  getSupportedVersions(): SIEVersion[] {
    return Array.from(this.formatters.keys()).sort();
  }
  
  /**
   * Check if specific version is supported
   */
  isVersionSupported(version: SIEVersion): boolean {
    return this.formatters.has(version);
  }
  
  /**
   * Register a new formatter (for extensibility)
   * Follows Open/Closed Principle
   */
  registerFormatter(version: SIEVersion, formatterFactory: () => SIEFormatter): void {
    this.formatters.set(version, formatterFactory);
  }
  
  /**
   * Unregister a formatter
   */
  unregisterFormatter(version: SIEVersion): boolean {
    return this.formatters.delete(version);
  }
}

/**
 * Singleton factory instance for convenient access
 */
export const sieFormatterFactory = new DefaultSIEFormatterFactory();

/**
 * Convenience function for creating formatters
 */
export const createSIEFormatter = (version: SIEVersion): SIEFormatter => {
  return sieFormatterFactory.createFormatter(version);
};

/**
 * Type-safe exhaustive formatter creation
 * Ensures all SIE versions are handled at compile time
 */
export function createFormatterExhaustive(version: SIEVersion): SIEFormatter {
  switch (version) {
    case SIEVersion.TYPE_1:
      return new SIE1Formatter();
      
    case SIEVersion.TYPE_2:
      return new SIE2Formatter();
      
    case SIEVersion.TYPE_3:
      return new SIE3Formatter();
      
    case SIEVersion.TYPE_4:
      return new SIE4Formatter();
      
    case SIEVersion.TYPE_5:
      // TODO: Implement SIE5XMLFormatter
      throw new SIEVersionError(
        'SIE Type 5 XML formatter not yet implemented',
        version,
        [SIEVersion.TYPE_1, SIEVersion.TYPE_2, SIEVersion.TYPE_3, SIEVersion.TYPE_4]
      );
      
    default:
      // TypeScript ensures this is unreachable if all enum values are handled
      const _exhaustive: never = version;
      throw new SIEVersionError(
        `Unknown SIE version: ${version}`,
        version,
        [SIEVersion.TYPE_1, SIEVersion.TYPE_2, SIEVersion.TYPE_3, SIEVersion.TYPE_4]
      );
  }
}