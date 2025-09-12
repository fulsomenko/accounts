/**
 * SIE Error Types
 * Typed error hierarchy for SIE operations
 */

import { ValidationError } from './SIETypes.js';

/**
 * Base SIE error with context
 */
export abstract class SIEError extends Error {
  constructor(
    message: string,
    public readonly context?: Record<string, any>
  ) {
    super(message);
    this.name = this.constructor.name;
    
    // Ensure proper prototype chain for instanceof checks
    Object.setPrototypeOf(this, new.target.prototype);
  }
  
  /**
   * Get error details for logging
   */
  getDetails(): Record<string, any> {
    return {
      name: this.name,
      message: this.message,
      context: this.context,
      stack: this.stack
    };
  }
}

/**
 * Validation errors
 */
export class SIEValidationError extends SIEError {
  constructor(
    public readonly errors: ValidationError[],
    context?: Record<string, any>
  ) {
    const message = `Validation failed: ${errors.length} error(s)`;
    super(message, { ...context, errorCount: errors.length });
  }
  
  /**
   * Get errors by severity
   */
  getErrorsBySeverity(severity: 'error' | 'warning'): ValidationError[] {
    return this.errors.filter(error => error.severity === severity);
  }
  
  /**
   * Check if there are any blocking errors
   */
  hasBlockingErrors(): boolean {
    return this.errors.some(error => error.severity === 'error');
  }
}

/**
 * Format parsing errors
 */
export class SIEFormatError extends SIEError {
  constructor(
    message: string,
    public readonly lineNumber?: number,
    public readonly columnNumber?: number,
    context?: Record<string, any>
  ) {
    super(message, { 
      ...context, 
      lineNumber, 
      columnNumber 
    });
  }
  
  /**
   * Get formatted error location
   */
  getLocation(): string {
    if (this.lineNumber && this.columnNumber) {
      return `Line ${this.lineNumber}, Column ${this.columnNumber}`;
    } else if (this.lineNumber) {
      return `Line ${this.lineNumber}`;
    }
    return 'Unknown location';
  }
}

/**
 * Data access errors
 */
export class SIEDataError extends SIEError {
  constructor(
    message: string,
    public readonly dataPath?: string,
    public readonly originalError?: Error,
    context?: Record<string, any>
  ) {
    super(message, { 
      ...context, 
      dataPath,
      originalError: originalError?.message 
    });
  }
}

/**
 * Configuration errors
 */
export class SIEConfigurationError extends SIEError {
  constructor(
    message: string,
    public readonly configKey?: string,
    context?: Record<string, any>
  ) {
    super(message, { ...context, configKey });
  }
}

/**
 * Export/import operation errors
 */
export class SIEOperationError extends SIEError {
  constructor(
    message: string,
    public readonly operation: 'export' | 'import' | 'validate',
    public readonly stage?: string,
    context?: Record<string, any>
  ) {
    super(message, { ...context, operation, stage });
  }
}

/**
 * Version compatibility errors
 */
export class SIEVersionError extends SIEError {
  constructor(
    message: string,
    public readonly requestedVersion: number,
    public readonly supportedVersions: number[],
    context?: Record<string, any>
  ) {
    super(message, { 
      ...context, 
      requestedVersion, 
      supportedVersions 
    });
  }
}

/**
 * Result type for operations that can fail
 */
export type Result<T, E = SIEError> = 
  | { success: true; data: T; warnings?: string[] }
  | { success: false; error: E; partialData?: Partial<T> };

/**
 * Create a successful result
 */
export const success = <T>(data: T, warnings?: string[]): Result<T> => {
  const result: Result<T> = {
    success: true,
    data
  };
  if (warnings !== undefined) {
    result.warnings = warnings;
  }
  return result;
};

/**
 * Create a failed result
 */
export const failure = <T, E = SIEError>(
  error: E, 
  partialData?: Partial<T>
): Result<T, E> => {
  const result: Result<T, E> = {
    success: false,
    error
  };
  if (partialData !== undefined) {
    result.partialData = partialData;
  }
  return result;
};

/**
 * Type guard for successful results
 */
export const isSuccess = <T, E>(result: Result<T, E>): result is { success: true; data: T; warnings?: string[] } => {
  return result.success;
};

/**
 * Type guard for failed results
 */
export const isFailure = <T, E>(result: Result<T, E>): result is { success: false; error: E; partialData?: Partial<T> } => {
  return !result.success;
};