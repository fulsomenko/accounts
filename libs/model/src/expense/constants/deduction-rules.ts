import type { TaxDeduction } from '../types/deduction.js';

// Swedish tax deduction rules for game development business
export const TAX_DEDUCTION_RULES: TaxDeduction[] = [
  {
    category: 'development_tools',
    deductible_percentage: 100,
    level: 'fully_deductible',
    notes: 'Development software, game engines, asset stores'
  },
  {
    category: 'hosting_services', 
    deductible_percentage: 100,
    level: 'fully_deductible',
    notes: 'Web hosting, CDN, cloud services'
  },
  {
    category: 'hardware',
    deductible_percentage: 100,
    level: 'fully_deductible', 
    notes: 'Computers, peripherals, development hardware'
  },
  {
    category: 'software_licenses',
    deductible_percentage: 100,
    level: 'fully_deductible',
    notes: 'Code editors, design software, productivity tools'
  },
  {
    category: 'home_office',
    deductible_percentage: 50, // Typical reasonable percentage
    level: 'partially_deductible',
    notes: 'Portion of rent/electricity for dedicated workspace'
  },
  {
    category: 'communication',
    deductible_percentage: 100,
    level: 'fully_deductible',
    notes: 'Internet, phone bills for business use'
  },
  {
    category: 'professional_services',
    deductible_percentage: 100,
    level: 'fully_deductible',
    notes: 'Accounting, legal, consulting services'
  },
  {
    category: 'finance_costs',
    deductible_percentage: 100,
    level: 'fully_deductible',
    notes: 'Bank fees, payment processing fees'
  },
  {
    category: 'office_supplies',
    deductible_percentage: 100,
    level: 'fully_deductible',
    notes: 'Stationery, small office items'
  }
];