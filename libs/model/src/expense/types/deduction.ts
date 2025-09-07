export type DeductibilityLevel = 'fully_deductible' | 'partially_deductible' | 'non_deductible';

export interface TaxDeduction {
  category: string;
  deductible_percentage: number; // 0-100
  level: DeductibilityLevel;
  max_annual_amount?: number;
  notes?: string;
}