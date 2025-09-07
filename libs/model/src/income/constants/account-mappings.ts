import { IncomeCategory } from '../types/category.js';

// Mapping of income categories to Swedish BAS account numbers
export const INCOME_ACCOUNT_MAPPING: Record<IncomeCategory, number> = {
  'goods_sweden': 3001,      // Försäljning varor, Sverige
  'goods_eu': 3002,          // Försäljning varor, EU  
  'goods_export': 3003,      // Försäljning varor, export
  'services_sweden': 3051,   // Försäljning tjänster, Sverige
  'services_eu': 3052,       // Försäljning tjänster, EU
  'services_export': 3053,   // Försäljning tjänster, export (implied account)
  'consulting': 3051,        // Use general services account
  'software_license': 3051,  // Use general services account  
  'subscription': 3051,      // Use general services account
  'other_revenue': 3001      // Use general goods account as fallback
};

export const VAT_RATES_BY_CATEGORY: Record<IncomeCategory, number> = {
  'goods_sweden': 0.25,      // 25% VAT
  'goods_eu': 0.0,           // Reverse charge - no Swedish VAT
  'goods_export': 0.0,       // Export - no VAT
  'services_sweden': 0.25,   // 25% VAT
  'services_eu': 0.0,        // Reverse charge - no Swedish VAT  
  'services_export': 0.0,    // Export - no VAT
  'consulting': 0.25,        // 25% VAT (assuming domestic)
  'software_license': 0.25,  // 25% VAT (assuming domestic)
  'subscription': 0.25,      // 25% VAT (assuming domestic)
  'other_revenue': 0.25      // 25% VAT (default)
};

export function getAccountForIncomeCategory(category: IncomeCategory): number {
  return INCOME_ACCOUNT_MAPPING[category];
}

export function getVatRateForIncomeCategory(category: IncomeCategory): number {
  return VAT_RATES_BY_CATEGORY[category];
}