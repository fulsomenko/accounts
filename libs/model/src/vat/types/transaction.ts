import type { VatJurisdiction, SwedishVatCode } from './jurisdiction.js';

export interface VatTransaction {
  transaction_id: string;
  transaction_date: Date;
  customer_country: string;
  customer_vat_number?: string;
  jurisdiction: VatJurisdiction;
  gross_amount: number;
  net_amount: number;
  vat_amount: number;
  vat_rate: number;
  swedish_vat_code: SwedishVatCode;
  product_description: string;
  is_reverse_charge: boolean;
  is_digital_service: boolean;
  place_of_supply: string;
  evidence_of_supply?: string[];
  notes?: string;
}