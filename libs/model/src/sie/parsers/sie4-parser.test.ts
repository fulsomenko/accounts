// SIE4 Parser Tests
import { describe, it, expect, beforeEach } from 'vitest';
import { SIE4Parser } from './SIE4Parser.js';
import { isSuccess, isFailure } from '../types/SIEErrors.js';
import { SIEVersion } from '../types/SIEEnums.js';

describe('SIE4Parser', () => {
  let parser: SIE4Parser;

  beforeEach(() => {
    parser = new SIE4Parser();
  });

  describe('Basic Parsing', () => {
    it('should parse a minimal valid SIE file', () => {
      const content = `
#FLAGGA 0
#SIETYP 4
#PROGRAM "TestProgram" "1.0"
#GEN 20240115 "TestUser"
#FNAMN "Test Company AB"
#ORGNR 5565551234
#RAR 0 20240101 20241231
#VALUTA SEK
`;

      const result = parser.parse(content);

      expect(isSuccess(result)).toBe(true);
      if (isSuccess(result)) {
        expect(result.data.version).toBe(SIEVersion.TYPE_4);
        expect(result.data.companyInfo.name).toBe('Test Company AB');
        expect(result.data.companyInfo.organizationNumber).toBe('5565551234');
        expect(result.data.program).toBe('TestProgram');
        expect(result.data.programVersion).toBe('1.0');
      }
    });

    it('should parse accounts', () => {
      const content = `
#FLAGGA 0
#SIETYP 4
#FNAMN "Test Company"
#KONTO 1910 "Cash"
#KONTO 1930 "Bank Account"
#KONTO 3001 "Sales Revenue"
`;

      const result = parser.parse(content);

      expect(isSuccess(result)).toBe(true);
      if (isSuccess(result)) {
        expect(result.data.accounts).toHaveLength(3);
        expect(result.data.accounts[0]?.number).toBe(1910);
        expect(result.data.accounts[0]?.name).toBe('Cash');
        expect(result.data.accounts[1]?.number).toBe(1930);
        expect(result.data.accounts[2]?.number).toBe(3001);
      }
    });

    it('should parse vouchers with transactions', () => {
      const content = `
#FLAGGA 0
#SIETYP 4
#FNAMN "Test Company"
#VER A 1 20240115 "Test voucher"
{
#TRANS 1930 -1000 "Payment"
#TRANS 2440 1000 "Accounts Payable"
}
`;

      const result = parser.parse(content);

      expect(isSuccess(result)).toBe(true);
      if (isSuccess(result)) {
        expect(result.data.vouchers).toHaveLength(1);
        const voucher = result.data.vouchers[0];
        expect(voucher).toBeDefined();
        expect(voucher?.series).toBe('A');
        expect(voucher?.number).toBe(1);
        expect(voucher?.transactions).toHaveLength(2);
        expect(voucher?.transactions[0]?.account).toBe(1930);
        expect(voucher?.transactions[0]?.amount).toBe(-1000);
      }
    });
  });

  describe('Date Parsing', () => {
    it('should parse SIE date format correctly', () => {
      const content = `
#FLAGGA 0
#SIETYP 4
#FNAMN "Test Company"
#GEN 20241231 "User"
#RAR 0 20240101 20241231
`;

      const result = parser.parse(content);

      expect(isSuccess(result)).toBe(true);
      if (isSuccess(result)) {
        expect(result.data.generatedDate.getFullYear()).toBe(2024);
        expect(result.data.generatedDate.getMonth()).toBe(11); // December
        expect(result.data.generatedDate.getDate()).toBe(31);
      }
    });
  });

  describe('Account Balances', () => {
    it('should parse opening balances', () => {
      const content = `
#FLAGGA 0
#SIETYP 4
#FNAMN "Test Company"
#KONTO 1930 "Bank"
#IB 0 1930 50000
`;

      const result = parser.parse(content);

      expect(isSuccess(result)).toBe(true);
      if (isSuccess(result)) {
        const bankAccount = result.data.accounts.find(a => a.number === 1930);
        expect(bankAccount?.openingBalance).toBe(50000);
      }
    });

    it('should parse closing balances', () => {
      const content = `
#FLAGGA 0
#SIETYP 4
#FNAMN "Test Company"
#KONTO 1930 "Bank"
#UB 0 1930 75000
`;

      const result = parser.parse(content);

      expect(isSuccess(result)).toBe(true);
      if (isSuccess(result)) {
        const bankAccount = result.data.accounts.find(a => a.number === 1930);
        expect(bankAccount?.closingBalance).toBe(75000);
      }
    });
  });

  describe('Dimensions', () => {
    it('should parse dimension definitions', () => {
      const content = `
#FLAGGA 0
#SIETYP 4
#FNAMN "Test Company"
#DIM 1 "Cost Center"
#OBJEKT 1 100 "Sales Department"
#OBJEKT 1 200 "Admin Department"
`;

      const result = parser.parse(content);

      expect(isSuccess(result)).toBe(true);
      if (isSuccess(result)) {
        expect(result.data.dimensions).toHaveLength(1);
        expect(result.data.dimensions?.[0]?.name).toBe('Cost Center');
        expect(result.data.dimensions?.[0]?.objects).toHaveLength(2);
      }
    });
  });

  describe('Address Parsing', () => {
    it('should parse address fields', () => {
      const content = `
#FLAGGA 0
#SIETYP 4
#FNAMN "Test Company"
#ADRESS "John Doe" "Street 123" "12345" "Stockholm" "08-1234567"
`;

      const result = parser.parse(content);

      expect(isSuccess(result)).toBe(true);
      if (isSuccess(result)) {
        const address = result.data.companyInfo.address;
        expect(address?.contact).toBe('John Doe');
        expect(address?.street).toBe('Street 123');
        expect(address?.postalCode).toBe('12345');
        expect(address?.city).toBe('Stockholm');
        expect(address?.phone).toBe('08-1234567');
      }
    });
  });

  describe('SIE Version Detection', () => {
    it('should detect SIE Type 1', () => {
      const content = `
#SIETYP 1
#FNAMN "Test"
`;
      const result = parser.parse(content);
      expect(isSuccess(result)).toBe(true);
      if (isSuccess(result)) {
        expect(result.data.version).toBe(SIEVersion.TYPE_1);
      }
    });

    it('should detect SIE Type 2', () => {
      const content = `
#SIETYP 2
#FNAMN "Test"
`;
      const result = parser.parse(content);
      expect(isSuccess(result)).toBe(true);
      if (isSuccess(result)) {
        expect(result.data.version).toBe(SIEVersion.TYPE_2);
      }
    });

    it('should detect SIE Type 4', () => {
      const content = `
#SIETYP 4
#FNAMN "Test"
`;
      const result = parser.parse(content);
      expect(isSuccess(result)).toBe(true);
      if (isSuccess(result)) {
        expect(result.data.version).toBe(SIEVersion.TYPE_4);
      }
    });
  });

  describe('Error Handling', () => {
    it('should fail if company name is missing', () => {
      const content = `
#FLAGGA 0
#SIETYP 4
`;

      const result = parser.parse(content);

      expect(isFailure(result)).toBe(true);
      if (isFailure(result)) {
        expect(result.error.context?.errors).toBeDefined();
      }
    });

    it('should handle empty content', () => {
      const result = parser.parse('');

      expect(isFailure(result)).toBe(true);
    });

    it('should record warnings for unknown labels', () => {
      const content = `
#FNAMN "Test Company"
#UNKNOWN_LABEL value
`;

      const result = parser.parse(content);

      expect(isSuccess(result)).toBe(true);
      if (isSuccess(result)) {
        expect(result.warnings?.some(w => w.includes('Unknown label'))).toBe(true);
      }
    });
  });

  describe('Line Ending Handling', () => {
    it('should handle Windows line endings (CRLF)', () => {
      const content = '#FNAMN "Test"\r\n#ORGNR 1234567890\r\n';

      const result = parser.parse(content);

      expect(isSuccess(result)).toBe(true);
    });

    it('should handle Unix line endings (LF)', () => {
      const content = '#FNAMN "Test"\n#ORGNR 1234567890\n';

      const result = parser.parse(content);

      expect(isSuccess(result)).toBe(true);
    });

    it('should handle Mac classic line endings (CR)', () => {
      const content = '#FNAMN "Test"\r#ORGNR 1234567890\r';

      const result = parser.parse(content);

      expect(isSuccess(result)).toBe(true);
    });
  });

  describe('Multiple Fiscal Years', () => {
    it('should parse multiple fiscal year definitions', () => {
      const content = `
#FNAMN "Test Company"
#RAR 0 20240101 20241231
#RAR -1 20230101 20231231
#RAR -2 20220101 20221231
`;

      const result = parser.parse(content);

      expect(isSuccess(result)).toBe(true);
      if (isSuccess(result)) {
        expect(result.data.companyInfo.fiscalYears).toHaveLength(3);
      }
    });
  });

  describe('getErrors and getWarnings', () => {
    it('should provide access to errors', () => {
      const content = `
#FNAMN "Test"
#INVALID_FORMAT
`;

      parser.parse(content);
      const warnings = parser.getWarnings();

      expect(warnings.length).toBeGreaterThan(0);
    });

    it('should clear state between parses', () => {
      parser.parse('#FNAMN "First"');
      const firstWarnings = parser.getWarnings();

      parser.parse('#FNAMN "Second"');
      const secondWarnings = parser.getWarnings();

      // Warnings should not accumulate
      expect(secondWarnings.length).toBeLessThanOrEqual(firstWarnings.length);
    });
  });
});
