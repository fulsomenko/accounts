/**
 * Expense Category Types
 * Re-exports from @accounting/types for backwards compatibility
 */

import { ExpenseCategory as ExpenseCategoryEnum } from '@accounting/types';

// For backwards compatibility, export as a type union matching original definition
export type ExpenseCategory =
  | 'office_supplies'
  | 'travel'
  | 'meals'
  | 'marketing'
  | 'software'
  | 'equipment'
  | 'rent'
  | 'utilities'
  | 'phone'
  | 'internet'
  | 'insurance'
  | 'consulting'
  | 'legal'
  | 'accounting'
  | 'bank_fees'
  | 'other';

// Also export the enum for new code
export { ExpenseCategoryEnum };
