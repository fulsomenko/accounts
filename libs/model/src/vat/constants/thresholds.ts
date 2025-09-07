// Swedish VAT registration thresholds and limits
export const SWEDISH_VAT_THRESHOLDS = {
  MANDATORY_REGISTRATION: 30000, // SEK per 12 months
  QUARTERLY_REPORTING: 40000000, // SEK annual turnover
  MONTHLY_REPORTING: 40000000,   // SEK annual turnover 
  EU_OSS_THRESHOLD: 100000       // Approximate SEK equivalent for EU One Stop Shop
} as const;

// EU member states and their country codes
export const EU_COUNTRY_CODES = [
  'AT', 'BE', 'BG', 'CY', 'CZ', 'DE', 'DK', 'EE', 'ES', 'FI',
  'FR', 'GR', 'HR', 'HU', 'IE', 'IT', 'LT', 'LU', 'LV', 'MT', 
  'NL', 'PL', 'PT', 'RO', 'SE', 'SI', 'SK'
] as const;