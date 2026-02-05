/**
 * SIE Constants
 * Common values used in SIE file processing
 */

/**
 * Voucher Series (Common Swedish patterns)
 */
export const VOUCHER_SERIES = {
  MANUAL: 'A',
  SALES: 'F',
  PURCHASE: 'K',
  BANK: 'B',
  CASH: 'KA',
  WAGES: 'L',
  OPENING: 'IB',
  CLOSING: 'UB',
} as const;

export type VoucherSeries = (typeof VOUCHER_SERIES)[keyof typeof VOUCHER_SERIES];

/**
 * SIE field names used in file format
 */
export const SIE_FIELDS = {
  FLAGGA: '#FLAGGA',
  FORMAT: '#FORMAT',
  SIETYP: '#SIETYP',
  PROGRAM: '#PROGRAM',
  GEN: '#GEN',
  FNAMN: '#FNAMN',
  FNR: '#FNR',
  ORGNR: '#ORGNR',
  BKOD: '#BKOD',
  ADRESS: '#ADRESS',
  KPTYP: '#KPTYP',
  RAR: '#RAR',
  KONTO: '#KONTO',
  KTYP: '#KTYP',
  SRU: '#SRU',
  IB: '#IB',
  UB: '#UB',
  RES: '#RES',
  TRANS: '#TRANS',
  VER: '#VER',
  RTRANS: '#RTRANS',
  BTRANS: '#BTRANS',
} as const;

/**
 * Default SIE currency (Swedish Krona)
 */
export const SIE_DEFAULT_CURRENCY = 'SEK';
