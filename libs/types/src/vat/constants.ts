/**
 * VAT Constants
 * Swedish and EU VAT rules and rates
 */

import { VatJurisdiction, VatStatus } from './enums.js';
import type { VatRule } from './enums.js';

/**
 * Swedish VAT rules for game development business
 */
export const VAT_RULES: VatRule[] = [
  {
    jurisdiction: VatJurisdiction.SE,
    country_code: 'SE',
    product_type: 'digital_goods',
    vat_rate: 25,
    status: VatStatus.STANDARD,
    notes: 'Swedish customers - standard VAT rate for digital games',
  },
  {
    jurisdiction: VatJurisdiction.EU,
    product_type: 'digital_goods',
    vat_rate: 0,
    status: VatStatus.STANDARD,
    threshold_sek: 100000,
    notes: 'EU customers - VAT at customer country rate, Swedish company collects',
  },
  {
    jurisdiction: VatJurisdiction.NON_EU,
    product_type: 'digital_goods',
    vat_rate: 0,
    status: VatStatus.EXEMPT,
    notes: 'Export sales - no Swedish VAT',
  },
];

/**
 * EU member state VAT rates for digital services (2024)
 */
export const EU_DIGITAL_VAT_RATES: Record<string, number> = {
  AT: 20, // Austria
  BE: 21, // Belgium
  BG: 20, // Bulgaria
  CY: 19, // Cyprus
  CZ: 21, // Czech Republic
  DE: 19, // Germany
  DK: 25, // Denmark
  EE: 22, // Estonia
  ES: 21, // Spain
  FI: 24, // Finland
  FR: 20, // France
  GR: 24, // Greece
  HR: 25, // Croatia
  HU: 27, // Hungary
  IE: 23, // Ireland
  IT: 22, // Italy
  LT: 21, // Lithuania
  LU: 17, // Luxembourg
  LV: 21, // Latvia
  MT: 18, // Malta
  NL: 21, // Netherlands
  PL: 23, // Poland
  PT: 23, // Portugal
  RO: 19, // Romania
  SE: 25, // Sweden
  SI: 22, // Slovenia
  SK: 20, // Slovakia
};

/**
 * Swedish VAT registration thresholds and limits
 */
export const SWEDISH_VAT_THRESHOLDS = {
  MANDATORY_REGISTRATION: 30000,
  QUARTERLY_REPORTING: 40000000,
  MONTHLY_REPORTING: 40000000,
  EU_OSS_THRESHOLD: 100000,
} as const;

/**
 * EU member state country codes
 */
export const EU_COUNTRY_CODES = [
  'AT',
  'BE',
  'BG',
  'CY',
  'CZ',
  'DE',
  'DK',
  'EE',
  'ES',
  'FI',
  'FR',
  'GR',
  'HR',
  'HU',
  'IE',
  'IT',
  'LT',
  'LU',
  'LV',
  'MT',
  'NL',
  'PL',
  'PT',
  'RO',
  'SE',
  'SI',
  'SK',
] as const;

export type EUCountryCode = (typeof EU_COUNTRY_CODES)[number];
