/**
 * VAT Jurisdiction Types
 * Re-exports from @accounting/types for backwards compatibility
 */

import {
  VatJurisdiction as VatJurisdictionEnum,
  SwedishVatCode as SwedishVatCodeEnum,
  VatStatus,
} from '@accounting/types';

import type { VatProductType } from '@accounting/types';

// For backwards compatibility, export as type unions matching original definitions
export type VatJurisdiction = 'SE' | 'EU' | 'NON_EU';
export type SwedishVatCode = '00' | '06' | '12' | '25' | 'EU' | 'EX';

// Also export the enums for new code
export { VatJurisdictionEnum, SwedishVatCodeEnum };

/**
 * VAT Rule interface
 */
export interface VatRule {
  jurisdiction: VatJurisdiction;
  country_code?: string;
  product_type: VatProductType;
  vat_rate: number;
  status: VatStatus;
  threshold_sek?: number;
  notes?: string;
}
