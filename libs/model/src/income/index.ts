// Income types
export type { IncomeCategory } from './types/category.js';
export type { 
  IncomeEntry, 
  IncomeCreateInput, 
  IncomeUpdateInput,
  IncomeSummary 
} from './types/income.js';

// Income constants
export { 
  INCOME_CATEGORY_LABELS 
} from './types/category.js';

export { 
  INCOME_ACCOUNT_MAPPING,
  VAT_RATES_BY_CATEGORY,
  getAccountForIncomeCategory,
  getVatRateForIncomeCategory
} from './constants/account-mappings.js';