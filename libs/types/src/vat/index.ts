/**
 * VAT Types
 * Swedish and EU VAT compliance types
 */

export {
  VatStatus,
  VatJurisdiction,
  SwedishVatCode,
} from './enums.js';

export type { VatRate, VatProductType, VatRule } from './enums.js';

export {
  VAT_RULES,
  EU_DIGITAL_VAT_RATES,
  SWEDISH_VAT_THRESHOLDS,
  EU_COUNTRY_CODES,
} from './constants.js';

export type { EUCountryCode } from './constants.js';
