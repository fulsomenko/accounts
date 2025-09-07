export type VatJurisdiction = 'SE' | 'EU' | 'NON_EU';

export type SwedishVatCode = '00' | '06' | '12' | '25' | 'EU' | 'EX';

export interface VatRule {
  jurisdiction: VatJurisdiction;
  country_code?: string;
  product_type: 'digital_goods' | 'services' | 'physical_goods';
  vat_rate: number;
  status: 'standard' | 'reduced' | 'exempt' | 'reverse_charge';
  threshold_sek?: number; // Registration threshold
  notes?: string;
}