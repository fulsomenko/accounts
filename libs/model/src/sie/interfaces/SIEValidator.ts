/**
 * SIE Validator Interface
 * Provides abstraction for validating SIE data
 * Follows Single Responsibility Principle - only validates data
 */

import { SIEData, SIEFile, ValidationResult, ValidationError } from '../types/SIETypes.js';

/**
 * Main validator interface
 */
export interface SIEValidator {
  /**
   * Validate SIE data structure and business rules
   */
  validate(data: SIEData): ValidationResult;
  
  /**
   * Validate SIE file content
   */
  validateFile(file: SIEFile): ValidationResult;
  
  /**
   * Get validation rules applied by this validator
   */
  getValidationRules(): string[];
}

/**
 * Schema validator interface
 * Follows Interface Segregation Principle
 */
export interface SIESchemaValidator {
  /**
   * Validate data structure only
   */
  validateStructure(data: SIEData): ValidationResult;
  
  /**
   * Validate required fields
   */
  validateRequiredFields(data: SIEData): ValidationError[];
  
  /**
   * Validate data types
   */
  validateDataTypes(data: SIEData): ValidationError[];
}

/**
 * Business rules validator interface
 * Follows Interface Segregation Principle
 */
export interface SIEBusinessValidator {
  /**
   * Validate accounting business rules
   */
  validateBusinessRules(data: SIEData): ValidationResult;
  
  /**
   * Validate account number ranges (BAS compliance)
   */
  validateAccountNumbers(data: SIEData): ValidationError[];
  
  /**
   * Validate voucher balance (debits = credits)
   */
  validateVoucherBalances(data: SIEData): ValidationError[];
  
  /**
   * Validate fiscal year consistency
   */
  validateFiscalYears(data: SIEData): ValidationError[];
}

/**
 * Validation rule interface
 * Follows Open/Closed Principle - can add new rules without modifying validator
 */
export interface ValidationRule {
  /**
   * Apply validation rule
   */
  validate(data: SIEData): ValidationError[];
  
  /**
   * Get rule priority (lower = higher priority)
   */
  getPriority(): number;
  
  /**
   * Get rule name for reporting
   */
  getRuleName(): string;
  
  /**
   * Check if rule applies to specific SIE version
   */
  appliesTo(version: number): boolean;
}

/**
 * Composite validator that combines multiple validators
 * Follows Composite Pattern
 */
export interface CompositeValidator extends SIEValidator {
  /**
   * Add a validator to the composite
   */
  addValidator(validator: SIEValidator): void;
  
  /**
   * Remove a validator from the composite
   */
  removeValidator(validator: SIEValidator): void;
  
  /**
   * Get all validators in the composite
   */
  getValidators(): SIEValidator[];
}