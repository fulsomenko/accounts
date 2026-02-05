/**
 * Income Enums
 * Types for revenue categorization
 */

/**
 * Income categories based on Swedish BAS chart of accounts
 */
export enum IncomeCategory {
  GOODS_SWEDEN = 'goods_sweden',
  GOODS_EU = 'goods_eu',
  GOODS_EXPORT = 'goods_export',
  SERVICES_SWEDEN = 'services_sweden',
  SERVICES_EU = 'services_eu',
  SERVICES_EXPORT = 'services_export',
  CONSULTING = 'consulting',
  SOFTWARE_LICENSE = 'software_license',
  SUBSCRIPTION = 'subscription',
  OTHER_REVENUE = 'other_revenue',
}

/**
 * Human-readable labels for income categories
 */
export const INCOME_CATEGORY_LABELS: Record<IncomeCategory, string> = {
  [IncomeCategory.GOODS_SWEDEN]: 'Sale of goods (Sweden)',
  [IncomeCategory.GOODS_EU]: 'Sale of goods (EU)',
  [IncomeCategory.GOODS_EXPORT]: 'Sale of goods (Export)',
  [IncomeCategory.SERVICES_SWEDEN]: 'Services (Sweden)',
  [IncomeCategory.SERVICES_EU]: 'Services (EU)',
  [IncomeCategory.SERVICES_EXPORT]: 'Services (Export)',
  [IncomeCategory.CONSULTING]: 'Consulting services',
  [IncomeCategory.SOFTWARE_LICENSE]: 'Software licensing',
  [IncomeCategory.SUBSCRIPTION]: 'Subscription revenue',
  [IncomeCategory.OTHER_REVENUE]: 'Other revenue',
};
