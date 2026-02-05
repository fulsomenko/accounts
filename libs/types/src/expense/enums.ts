/**
 * Expense Enums
 * Types for expense tracking and categorization
 */

/**
 * Expense categories based on Swedish BAS chart of accounts
 */
export enum ExpenseCategory {
  OFFICE_SUPPLIES = 'office_supplies',
  TRAVEL = 'travel',
  MEALS = 'meals',
  MARKETING = 'marketing',
  SOFTWARE = 'software',
  EQUIPMENT = 'equipment',
  RENT = 'rent',
  UTILITIES = 'utilities',
  PHONE = 'phone',
  INTERNET = 'internet',
  INSURANCE = 'insurance',
  CONSULTING = 'consulting',
  LEGAL = 'legal',
  ACCOUNTING = 'accounting',
  BANK_FEES = 'bank_fees',
  OTHER = 'other',
}

/**
 * Tax deductibility levels for expenses
 */
export enum DeductibilityLevel {
  FULLY_DEDUCTIBLE = 'fully_deductible',
  PARTIALLY_DEDUCTIBLE = 'partially_deductible',
  NON_DEDUCTIBLE = 'non_deductible',
}
