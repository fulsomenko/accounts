import type { VatRule } from '../types/jurisdiction.js';

// Swedish VAT rates and EU digital services rules for game sales
export const VAT_RULES: VatRule[] = [
  // Swedish domestic sales
  {
    jurisdiction: 'SE',
    country_code: 'SE',
    product_type: 'digital_goods',
    vat_rate: 25,
    status: 'standard',
    notes: 'Swedish customers - standard VAT rate for digital games'
  },
  
  // EU digital services (place of consumption rule)
  {
    jurisdiction: 'EU',
    product_type: 'digital_goods', 
    vat_rate: 0, // Rate depends on customer country
    status: 'standard',
    threshold_sek: 100000, // Approximate threshold for EU VAT registration
    notes: 'EU customers - VAT at customer country rate, Swedish company collects'
  },
  
  // Non-EU sales (export)
  {
    jurisdiction: 'NON_EU',
    product_type: 'digital_goods',
    vat_rate: 0,
    status: 'exempt',
    notes: 'Export sales - no Swedish VAT'
  }
];

// EU member state VAT rates for digital services (2024)
export const EU_DIGITAL_VAT_RATES: Record<string, number> = {
  'AT': 20, // Austria
  'BE': 21, // Belgium  
  'BG': 20, // Bulgaria
  'CY': 19, // Cyprus
  'CZ': 21, // Czech Republic
  'DE': 19, // Germany
  'DK': 25, // Denmark
  'EE': 22, // Estonia
  'ES': 21, // Spain
  'FI': 24, // Finland
  'FR': 20, // France
  'GR': 24, // Greece
  'HR': 25, // Croatia
  'HU': 27, // Hungary
  'IE': 23, // Ireland
  'IT': 22, // Italy
  'LT': 21, // Lithuania
  'LU': 17, // Luxembourg
  'LV': 21, // Latvia
  'MT': 18, // Malta
  'NL': 21, // Netherlands
  'PL': 23, // Poland
  'PT': 23, // Portugal
  'RO': 19, // Romania
  'SE': 25, // Sweden
  'SI': 22, // Slovenia
  'SK': 20  // Slovakia
};