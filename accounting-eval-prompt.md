# Accounting Software Compliance Evaluation Prompt

Use this prompt with Claude Code to evaluate your bookkeeping/accounting codebase against Swedish legal requirements.

---

## Prompt

You are an expert auditor evaluating a Swedish accounting software codebase for completeness and compliance with Swedish law. The software is being built for a small privat aktiebolag (private limited company) with a single owner, no employees, and minimal transactions.

Evaluate the codebase against every requirement below. For each item, report one of:
- ✅ IMPLEMENTED — the feature exists and appears correct
- ⚠️ PARTIAL — some implementation exists but is incomplete or potentially non-compliant
- ❌ MISSING — not implemented
- ➖ NOT APPLICABLE — explain why

Provide specific file/line references for implemented features and concrete implementation guidance for missing ones.

---

### 1. BOKFÖRINGSLAGEN (BFL) — Swedish Bookkeeping Act (SFS 1999:1078)

#### 1.1 Double-entry bookkeeping (dubbel bokföring)
- [ ] Every transaction debits at least one account and credits at least one account
- [ ] Debit and credit sides always balance

#### 1.2 Verifikationer (vouchers/source documents)
- [ ] Every booking has a verifikation with a unique sequential number (verifikationsnummer)
- [ ] Each verifikation records: date of the business event (transaktionsdatum), date of booking (bokföringsdatum), amount, counterparties where applicable, and a description
- [ ] Verifikation numbers are sequential within a series with no gaps
- [ ] Support for multiple verifikationsserier (voucher series) e.g. A-series, B-series
- [ ] Verifikationer are immutable once finalized — corrections must be made via new verifikationer, not by editing existing ones

#### 1.3 Grundbokföring (journal / chronological record)
- [ ] All transactions can be presented in chronological order (registration order)
- [ ] The grundbok shows: verifikation number, date, accounts, amounts, description

#### 1.4 Huvudbokföring (general ledger / systematic record)
- [ ] All transactions can be presented in systematic order (by account)
- [ ] Each account shows: opening balance, all transactions, closing balance

#### 1.5 Löpande bokföring (continuous bookkeeping)
- [ ] Kontanta transaktioner (cash transactions) must be booked no later than the following business day
- [ ] Other transactions must be booked as soon as possible (senast vid periodens slut)
- [ ] The system enforces or at least tracks timeliness of bookings

#### 1.6 Arkivering (archiving)
- [ ] Räkenskapsinformation must be preserved for 7 years (7 år)
- [ ] Data must be stored in Sweden or accessible from Sweden
- [ ] Data must be readable/reproducible in its original form during the entire retention period
- [ ] The system should not allow permanent deletion of finalized records within the 7-year window

#### 1.7 Systemdokumentation
- [ ] The system can produce documentation describing the bookkeeping system (how accounts are organized, how verifikationer are numbered, etc.)

---

### 2. BAS-KONTOPLAN (Swedish Standard Chart of Accounts)

#### 2.1 Account structure
- [ ] 4-digit account numbers following BAS standard
- [ ] Kontoklass 1: Tillgångar (assets)
- [ ] Kontoklass 2: Eget kapital och skulder (equity and liabilities)
- [ ] Kontoklass 3: Intäkter (revenue)
- [ ] Kontoklass 4: Kostnader för varor/material (cost of goods)
- [ ] Kontoklass 5-6: Övriga externa kostnader (other external costs)
- [ ] Kontoklass 7: Personalkostnader (personnel costs) — may be minimal/empty for no-employee company
- [ ] Kontoklass 8: Finansiella poster och skatt (financial items and tax)

#### 2.2 Minimum accounts for a small AB
Verify that at least these accounts exist or can be created:
- [ ] 1930 Företagskonto/bank (business bank account)
- [ ] 2081 Aktiekapital (share capital)
- [ ] 2091 Balanserad vinst eller förlust (retained earnings)
- [ ] 2099 Årets resultat (current year result)
- [ ] 2440 Leverantörsskulder (accounts payable)
- [ ] 2610 Utgående moms 25% (output VAT 25%)
- [ ] 2641 Ingående moms (input VAT)
- [ ] 2650 Momsredovisningskonto (VAT settlement account)
- [ ] 2710 Personalskatt (if applicable later)
- [ ] 3000-series revenue accounts
- [ ] 5-6 series expense accounts (6570 bankkostnader, etc.)
- [ ] 8910 Skatt på årets resultat (tax on profit)

#### 2.3 SRU-koder
- [ ] Accounts are mapped to SRU codes (Standardiserat Räkenskapsutdrag) for Skatteverket reporting

---

### 3. ÅRSREDOVISNINGSLAGEN (ÅRL) — Annual Accounts Act

#### 3.1 Årsredovisning (annual report) generation
For a K2-company (smaller company applying BFNAR 2016:10), the system should generate:
- [ ] Balansräkning (balance sheet) following ÅRL uppställningsform
- [ ] Resultaträkning (income statement) — kostnadsslagsindelad (by nature of expense)
- [ ] Noter (notes) — at minimum: accounting principles, pledged assets, contingent liabilities
- [ ] Förvaltningsberättelse (management report) — at minimum: business description, significant events, expected future development

#### 3.2 Räkenskapsår (fiscal year)
- [ ] Support for standard calendar year (Jan 1 – Dec 31)
- [ ] Support for brutet räkenskapsår (non-calendar fiscal year) is a bonus
- [ ] First fiscal year may be longer or shorter than 12 months (up to 18 months)

#### 3.3 Bokslut (year-end closing)
- [ ] Year-end closing workflow: finalize current year, transfer result to balanserad vinst/förlust
- [ ] Opening balances for new year generated from prior year closing balances
- [ ] Bokslutstransaktioner (closing entries) clearly marked

---

### 4. MOMS (VAT)

#### 4.1 VAT handling
- [ ] Support for Swedish VAT rates: 25%, 12%, 6%, 0% (exempt)
- [ ] Automatic VAT calculation on transactions
- [ ] Momsredovisning (VAT declaration) report generation — showing utgående moms, ingående moms, moms att betala/få tillbaka
- [ ] Support for different momsperioder: monthly, quarterly, annual
- [ ] EU reverse charge handling (omvänd skattskyldighet) if selling/buying within EU

---

### 5. SKATTEVERKET REPORTING

#### 5.1 INK2 (corporate income tax return)
- [ ] The system can produce data needed for INK2 (or export it)
- [ ] Skattemässiga justeringar (tax adjustments) — e.g. ej avdragsgilla kostnader (non-deductible expenses)

#### 5.2 SRU export
- [ ] Export of account balances mapped to SRU codes for digital filing

---

### 6. SIE FILE FORMAT (Standard Import Export)

#### 6.1 SIE export
- [ ] SIE Type 1: Year-end balances (opening and closing balance per account)
- [ ] SIE Type 2: Period balances (monthly balance changes per account)
- [ ] SIE Type 4: Full transactions (all verifikationer with full detail)
- [ ] Correct SIE file structure with required headers: #FLAGGA, #PROGRAM, #FORMAT, #GEN, #SIETYP, #PROSA, #FNAMN, #FNR, #ORGNR, #ADRESS, #RAR, #KONTO, #SRU, #IB, #UB, #RES, #VER, #TRANS
- [ ] Character encoding: CP437 or UTF-8 with BOM (check current SIE spec)
- [ ] The export can be used by Skatteverket, auditors, and other accounting software

#### 6.2 SIE import (bonus)
- [ ] SIE Type 4 import for migrating data from other systems

---

### 7. KONTROLLBALANSRÄKNING (KBR) — Control Balance Sheet

- [ ] The system can detect when eget kapital < 50% of registered aktiekapital
- [ ] Alert/warning when KBR threshold is approached or breached
- [ ] Ability to generate a kontrollbalansräkning with adjusted asset values

---

### 8. DATA INTEGRITY AND AUDIT TRAIL

#### 8.1 Immutability
- [ ] Finalized verifikationer cannot be edited or deleted
- [ ] All corrections are made through new compensating entries (rättelseverifikationer)
- [ ] An audit log tracks who created/modified what and when

#### 8.2 Completeness
- [ ] No gaps in verifikation number sequences
- [ ] All accounts balance (total debit = total credit)
- [ ] Trial balance (råbalans) can be generated at any point

#### 8.3 Traceability
- [ ] Every transaction is traceable from grundbok → huvudbok → årsredovisning
- [ ] Every line in the årsredovisning is traceable back to individual transactions

---

### 9. REPORTS

Minimum required reports:
- [ ] Grundbok / verifikationsjournal (journal in chronological order)
- [ ] Huvudbok (general ledger by account)
- [ ] Råbalans / saldobalans (trial balance)
- [ ] Resultaträkning (income statement)
- [ ] Balansräkning (balance sheet)
- [ ] Momsrapport (VAT report)
- [ ] Årsredovisning (annual report — balance sheet + income statement + notes + management report)
- [ ] SIE export (types 1, 2, 4)

Bonus reports:
- [ ] Kassaflödesanalys (cash flow statement)
- [ ] K10 helper (data for owner's personal tax declaration)
- [ ] Kontrollbalansräkning

---

### 10. TECHNICAL REQUIREMENTS

- [ ] Data backup and restore capability
- [ ] Data stored in Sweden or EU (for compliance)
- [ ] Multi-year support (view and report across fiscal years)
- [ ] Currency: SEK as base currency
- [ ] Date format handling consistent with Swedish conventions
- [ ] The system correctly handles öre (Swedish cents) — amounts to 2 decimal places
- [ ] Rounding rules comply with Swedish standards

---

## Summary

After evaluating all sections, provide:

1. **Compliance score**: X/Y items implemented out of total required
2. **Critical gaps**: Items that MUST be implemented before the software can be legally used for bookkeeping
3. **Priority implementation order**: Ranked list of what to build next
4. **Legal risk assessment**: What could go wrong if the software is used as-is

The three non-negotiable requirements for legal compliance are:
1. Double-entry bookkeeping with immutable verifikationer
2. Grundbok + huvudbok that can be printed/exported
3. SIE Type 4 export (Skatteverket can request this at any audit)

Everything else adds safety and convenience, but those three are the legal floor.
