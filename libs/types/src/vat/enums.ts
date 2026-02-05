/**
 * VAT Enums
 * Value Added Tax types for Swedish and EU compliance
 */

/**
 * Swedish VAT rates (percentages)
 */
export type VatRate = 0 | 6 | 12 | 25;

/**
 * VAT status for transactions
 */
export enum VatStatus {
  STANDARD = 'standard',
  REDUCED = 'reduced',
  EXEMPT = 'exempt',
  REVERSE_CHARGE = 'reverse_charge',
}

/**
 * VAT jurisdiction categories
 */
export enum VatJurisdiction {
  SE = 'SE',
  EU = 'EU',
  NON_EU = 'NON_EU',
}

/**
 * Swedish VAT codes for reporting
 */
export enum SwedishVatCode {
  VAT_0 = '00',
  VAT_6 = '06',
  VAT_12 = '12',
  VAT_25 = '25',
  EU = 'EU',
  EXPORT = 'EX',
}

/**
 * Product type for VAT determination
 */
export type VatProductType = 'digital_goods' | 'services' | 'physical_goods';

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
