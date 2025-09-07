// Swedish revenue categories based on BAS chart of accounts
export type IncomeCategory = 
  | 'goods_sweden'      // 3001 - Försäljning varor, Sverige  
  | 'goods_eu'          // 3002 - Försäljning varor, EU
  | 'goods_export'      // 3003 - Försäljning varor, export
  | 'services_sweden'   // 3051 - Försäljning tjänster, Sverige
  | 'services_eu'       // 3052 - Försäljning tjänster, EU
  | 'services_export'   // 3053 - Försäljning tjänster, export (implied)
  | 'consulting'        // General consulting services
  | 'software_license'  // Software licensing revenue
  | 'subscription'      // Recurring subscription revenue
  | 'other_revenue';    // Other miscellaneous revenue

export const INCOME_CATEGORY_LABELS: Record<IncomeCategory, string> = {
  'goods_sweden': 'Sale of goods (Sweden)',
  'goods_eu': 'Sale of goods (EU)',
  'goods_export': 'Sale of goods (Export)',
  'services_sweden': 'Services (Sweden)',
  'services_eu': 'Services (EU)', 
  'services_export': 'Services (Export)',
  'consulting': 'Consulting services',
  'software_license': 'Software licensing',
  'subscription': 'Subscription revenue',
  'other_revenue': 'Other revenue'
};