/**
 * Payment Enums
 * Types for payment processing
 */

/**
 * Currency codes supported by the system
 */
export enum Currency {
  SEK = 'SEK',
  USD = 'USD',
  EUR = 'EUR',
  GBP = 'GBP',
  NOK = 'NOK',
  DKK = 'DKK',
}

/**
 * Payment status lifecycle
 */
export enum PaymentStatus {
  PENDING = 'pending',
  COMPLETED = 'completed',
  FAILED = 'failed',
  REFUNDED = 'refunded',
  DISPUTED = 'disputed',
}

/**
 * Supported payment processors
 */
export enum PaymentProcessor {
  STRIPE = 'stripe',
  PAYPAL = 'paypal',
  SWISH = 'swish',
  BANK_TRANSFER = 'bank_transfer',
}
