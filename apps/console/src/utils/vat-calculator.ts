import { EU_DIGITAL_VAT_RATES, EU_COUNTRY_CODES, type VatJurisdiction } from '@accounting/model';

export interface VatCalculation {
  gross_amount: number;
  net_amount: number;
  vat_amount: number;
  vat_rate: number;
  jurisdiction: VatJurisdiction;
  applicable_rate: number;
}

export function calculateVat(
  grossAmount: number,
  customerCountry: string,
  isDigitalService = true
): VatCalculation {
  let jurisdiction: VatJurisdiction;
  let vatRate = 0;

  // Determine jurisdiction
  if (customerCountry === 'SE') {
    jurisdiction = 'SE';
    vatRate = isDigitalService ? 25 : 25; // Swedish VAT
  } else if (EU_COUNTRY_CODES.includes(customerCountry as any)) {
    jurisdiction = 'EU';
    vatRate = EU_DIGITAL_VAT_RATES[customerCountry] || 0;
  } else {
    jurisdiction = 'NON_EU';
    vatRate = 0; // Export sales, no VAT
  }

  const vatAmount = (grossAmount * vatRate) / (100 + vatRate);
  const netAmount = grossAmount - vatAmount;

  return {
    gross_amount: grossAmount,
    net_amount: Math.round(netAmount * 100) / 100,
    vat_amount: Math.round(vatAmount * 100) / 100,
    vat_rate: vatRate,
    jurisdiction,
    applicable_rate: vatRate
  };
}

export function formatVatSummary(calculation: VatCalculation): string {
  return [
    `Gross Amount: ${calculation.gross_amount} SEK`,
    `Net Amount:   ${calculation.net_amount} SEK`,
    `VAT Amount:   ${calculation.vat_amount} SEK (${calculation.vat_rate}%)`,
    `Jurisdiction: ${calculation.jurisdiction}`
  ].join('\n');
}