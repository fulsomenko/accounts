/**
 * Income Category Types
 * Re-exports from @accounting/types for backwards compatibility
 */

import { IncomeCategory as IncomeCategoryEnum, INCOME_CATEGORY_LABELS } from '@accounting/types';

// For backwards compatibility, export as a type union matching original definition
export type IncomeCategory =
  | 'goods_sweden'
  | 'goods_eu'
  | 'goods_export'
  | 'services_sweden'
  | 'services_eu'
  | 'services_export'
  | 'consulting'
  | 'software_license'
  | 'subscription'
  | 'other_revenue';

// Re-export for backwards compatibility
export { INCOME_CATEGORY_LABELS };

// Also export the enum for new code
export { IncomeCategoryEnum };
