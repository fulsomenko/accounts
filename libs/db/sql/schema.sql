-- Swedish Accounting System Schema for Memes Studio AB
-- Compliant with Bokföringslagen (Swedish Accounting Act)

-- Chart of Accounts based on BAS (Bas Account Standard)
CREATE TABLE accounts (
    account_number INTEGER PRIMARY KEY,
    account_name VARCHAR(100) NOT NULL,
    account_type VARCHAR(20) NOT NULL CHECK (account_type IN ('asset', 'liability', 'equity', 'revenue', 'expense')),
    account_group VARCHAR(50), -- For grouping in reports
    vat_code VARCHAR(10), -- Swedish VAT codes (25%, 12%, 6%, 0%)
    is_active BOOLEAN DEFAULT true,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- Transaction headers (Grundbok entries)
CREATE TABLE transactions (
    transaction_id SERIAL PRIMARY KEY,
    transaction_date DATE NOT NULL,
    description VARCHAR(200) NOT NULL,
    voucher_number VARCHAR(20) UNIQUE NOT NULL, -- Verifikationsnummer
    reference VARCHAR(100), -- Invoice number, receipt reference, etc.
    created_by VARCHAR(50) DEFAULT 'system',
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    -- Ensure transaction is balanced (total debits = total credits)
    CONSTRAINT balanced_transaction CHECK (
        (SELECT COALESCE(SUM(debit_amount), 0) - COALESCE(SUM(credit_amount), 0) 
         FROM transaction_lines 
         WHERE transaction_id = transactions.transaction_id) = 0
    )
);

-- Transaction lines (Huvudbok entries) 
CREATE TABLE transaction_lines (
    line_id SERIAL PRIMARY KEY,
    transaction_id INTEGER REFERENCES transactions(transaction_id) ON DELETE CASCADE,
    account_number INTEGER REFERENCES accounts(account_number),
    description VARCHAR(200), -- Line-specific description
    debit_amount DECIMAL(12,2) DEFAULT 0 CHECK (debit_amount >= 0),
    credit_amount DECIMAL(12,2) DEFAULT 0 CHECK (credit_amount >= 0),
    vat_amount DECIMAL(12,2) DEFAULT 0,
    vat_rate DECIMAL(5,2) DEFAULT 0, -- 25.00 for 25% VAT
    -- Ensure each line has either debit OR credit, not both
    CONSTRAINT debit_or_credit CHECK (
        (debit_amount > 0 AND credit_amount = 0) OR 
        (credit_amount > 0 AND debit_amount = 0)
    )
);

-- Supporting documents (Verifikationer)
CREATE TABLE vouchers (
    voucher_id SERIAL PRIMARY KEY,
    transaction_id INTEGER REFERENCES transactions(transaction_id),
    file_name VARCHAR(255),
    file_path VARCHAR(500),
    file_type VARCHAR(50), -- 'receipt', 'invoice', 'bank_statement', etc.
    upload_date TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    file_size INTEGER,
    notes TEXT
);

-- Asset register (Inventarieförteckning)
CREATE TABLE assets (
    asset_id SERIAL PRIMARY KEY,
    asset_name VARCHAR(100) NOT NULL,
    asset_category VARCHAR(50), -- 'computer', 'software', 'furniture', etc.
    purchase_date DATE NOT NULL,
    purchase_price DECIMAL(12,2) NOT NULL,
    depreciation_method VARCHAR(20) DEFAULT 'straight_line',
    useful_life_years INTEGER DEFAULT 5,
    accumulated_depreciation DECIMAL(12,2) DEFAULT 0,
    disposal_date DATE,
    disposal_amount DECIMAL(12,2),
    account_number INTEGER REFERENCES accounts(account_number),
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- VAT reporting (Momsredovisning)
CREATE TABLE vat_periods (
    period_id SERIAL PRIMARY KEY,
    period_start DATE NOT NULL,
    period_end DATE NOT NULL,
    vat_payable DECIMAL(12,2) DEFAULT 0, -- Moms att betala
    vat_deductible DECIMAL(12,2) DEFAULT 0, -- Avdragsgill moms
    net_vat DECIMAL(12,2) DEFAULT 0, -- Net amount to pay/receive
    submitted_date DATE,
    status VARCHAR(20) DEFAULT 'draft' CHECK (status IN ('draft', 'submitted', 'paid'))
);

-- Customer/Supplier register
CREATE TABLE contacts (
    contact_id SERIAL PRIMARY KEY,
    contact_type VARCHAR(20) CHECK (contact_type IN ('customer', 'supplier', 'both')),
    name VARCHAR(100) NOT NULL,
    org_number VARCHAR(20), -- Swedish organization number
    vat_number VARCHAR(30), -- EU VAT number for international sales
    address TEXT,
    email VARCHAR(100),
    phone VARCHAR(20),
    payment_terms INTEGER DEFAULT 30, -- Days
    is_active BOOLEAN DEFAULT true,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- Bank accounts
CREATE TABLE bank_accounts (
    account_id SERIAL PRIMARY KEY,
    bank_name VARCHAR(50) NOT NULL,
    account_number VARCHAR(30) NOT NULL,
    account_name VARCHAR(100),
    currency VARCHAR(3) DEFAULT 'SEK',
    ledger_account INTEGER REFERENCES accounts(account_number),
    is_active BOOLEAN DEFAULT true
);

-- Bank transactions (for reconciliation)
CREATE TABLE bank_transactions (
    bank_transaction_id SERIAL PRIMARY KEY,
    bank_account_id INTEGER REFERENCES bank_accounts(account_id),
    transaction_date DATE NOT NULL,
    amount DECIMAL(12,2) NOT NULL,
    description VARCHAR(200),
    reference VARCHAR(100),
    reconciled_transaction_id INTEGER REFERENCES transactions(transaction_id),
    reconciled_date DATE,
    imported_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- Standard Swedish chart of accounts (BAS-kontoplan)
INSERT INTO accounts (account_number, account_name, account_type, account_group) VALUES
-- ASSETS (1000-1999)
(1910, 'Företagskonto Handelsbanken', 'asset', 'Bank accounts'),
(1920, 'Plusgiro', 'asset', 'Bank accounts'),
(1930, 'Kundfordringar', 'asset', 'Receivables'),
(1940, 'Övriga fordringar', 'asset', 'Receivables'),
(1500, 'Datorer', 'asset', 'Equipment'),
(1510, 'Inventarier och verktyg', 'asset', 'Equipment'),

-- LIABILITIES & EQUITY (2000-2999)
(2081, 'Leverantörsskulder', 'liability', 'Payables'),
(2098, 'Övriga kortfristiga skulder', 'liability', 'Payables'),
(2510, 'Skulder för skatter och avgifter', 'liability', 'Tax liabilities'),
(2610, 'Utgående moms 25%', 'liability', 'VAT'),
(2611, 'Utgående moms 12%', 'liability', 'VAT'),
(2612, 'Utgående moms 6%', 'liability', 'VAT'),
(2640, 'Ingående moms', 'asset', 'VAT'),
(2399, 'Aktiekapital', 'equity', 'Share capital'),
(2099, 'Balanserad vinst/förlust', 'equity', 'Retained earnings'),

-- REVENUE (3000-3999)
(3000, 'Försäljning spel - Sverige', 'revenue', 'Game sales'),
(3001, 'Försäljning spel - EU', 'revenue', 'Game sales'),
(3002, 'Försäljning spel - Tredje land', 'revenue', 'Game sales'),
(3100, 'Konsulttjänster', 'revenue', 'Services'),
(3740, 'Öres- och kronutjämning', 'revenue', 'Other'),

-- EXPENSES (4000-8999)
(4000, 'Inköp utvecklingsverktyg', 'expense', 'Development costs'),
(5010, 'Lokalhyra', 'expense', 'Premises'),
(5460, 'Förbrukningsinventarier', 'expense', 'Office supplies'),
(6000, 'Kontorsmaterial', 'expense', 'Office'),
(6100, 'Telefon', 'expense', 'Communication'),
(6110, 'Internet', 'expense', 'Communication'),
(6212, 'Programlicenser', 'expense', 'Software'),
(6250, 'Datakommunikation', 'expense', 'IT'),
(6540, 'IT-tjänster', 'expense', 'IT'),
(7220, 'Bokföringskostnader', 'expense', 'Administration'),
(7281, 'Bankkostnader', 'expense', 'Finance'),
(7510, 'Redovisningskonsult', 'expense', 'Professional services'),
(7832, 'Avskrivning inventarier', 'expense', 'Depreciation'),
(8910, 'Ränteintäkter', 'revenue', 'Financial income'),
(8999, 'Övriga finansiella kostnader', 'expense', 'Financial costs');

-- Create indexes for performance
CREATE INDEX idx_transactions_date ON transactions(transaction_date);
CREATE INDEX idx_transactions_voucher ON transactions(voucher_number);
CREATE INDEX idx_transaction_lines_account ON transaction_lines(account_number);
CREATE INDEX idx_transaction_lines_transaction ON transaction_lines(transaction_id);
CREATE INDEX idx_bank_transactions_date ON bank_transactions(transaction_date);
CREATE INDEX idx_bank_transactions_reconciled ON bank_transactions(reconciled_transaction_id);

-- Views for common reports

-- Trial Balance (Provsaldo)
CREATE VIEW trial_balance AS
SELECT 
    a.account_number,
    a.account_name,
    a.account_type,
    COALESCE(SUM(tl.debit_amount), 0) AS total_debit,
    COALESCE(SUM(tl.credit_amount), 0) AS total_credit,
    COALESCE(SUM(tl.debit_amount), 0) - COALESCE(SUM(tl.credit_amount), 0) AS balance
FROM accounts a
LEFT JOIN transaction_lines tl ON a.account_number = tl.account_number
LEFT JOIN transactions t ON tl.transaction_id = t.transaction_id
WHERE a.is_active = true
GROUP BY a.account_number, a.account_name, a.account_type
ORDER BY a.account_number;

-- Income Statement accounts (Resultaträkning)
CREATE VIEW income_statement AS
SELECT 
    a.account_number,
    a.account_name,
    a.account_group,
    CASE 
        WHEN a.account_type = 'revenue' THEN COALESCE(SUM(tl.credit_amount), 0) - COALESCE(SUM(tl.debit_amount), 0)
        WHEN a.account_type = 'expense' THEN COALESCE(SUM(tl.debit_amount), 0) - COALESCE(SUM(tl.credit_amount), 0)
        ELSE 0
    END AS amount
FROM accounts a
LEFT JOIN transaction_lines tl ON a.account_number = tl.account_number
LEFT JOIN transactions t ON tl.transaction_id = t.transaction_id
WHERE a.account_type IN ('revenue', 'expense')
    AND a.is_active = true
GROUP BY a.account_number, a.account_name, a.account_group, a.account_type
ORDER BY a.account_number;

-- Balance Sheet accounts (Balansräkning)
CREATE VIEW balance_sheet AS
SELECT 
    a.account_number,
    a.account_name,
    a.account_group,
    a.account_type,
    CASE 
        WHEN a.account_type IN ('asset', 'expense') THEN 
            COALESCE(SUM(tl.debit_amount), 0) - COALESCE(SUM(tl.credit_amount), 0)
        WHEN a.account_type IN ('liability', 'equity', 'revenue') THEN 
            COALESCE(SUM(tl.credit_amount), 0) - COALESCE(SUM(tl.debit_amount), 0)
        ELSE 0
    END AS balance
FROM accounts a
LEFT JOIN transaction_lines tl ON a.account_number = tl.account_number
LEFT JOIN transactions t ON tl.transaction_id = t.transaction_id
WHERE a.account_type IN ('asset', 'liability', 'equity')
    AND a.is_active = true
GROUP BY a.account_number, a.account_name, a.account_group, a.account_type
ORDER BY a.account_number;

-- Unreconciled bank transactions
CREATE VIEW unreconciled_bank_transactions AS
SELECT 
    bt.*,
    ba.bank_name,
    ba.account_name
FROM bank_transactions bt
JOIN bank_accounts ba ON bt.bank_account_id = ba.account_id
WHERE bt.reconciled_transaction_id IS NULL
ORDER BY bt.transaction_date DESC;

-- Example transactions for indie web game studio

-- Initial setup costs
-- INSERT INTO transactions (transaction_date, description, voucher_number) 
-- VALUES ('2024-10-15', 'Gaming computer purchase', 'V002');
-- INSERT INTO transaction_lines (transaction_id, account_number, debit_amount, credit_amount) VALUES 
-- (2, 4000, 15000, 0),   -- Computer hardware
-- (2, 1910, 0, 15000);   -- Bank payment

-- Monthly web hosting
-- INSERT INTO transactions (transaction_date, description, voucher_number) 
-- VALUES ('2024-11-01', 'DigitalOcean hosting November', 'V015');
-- INSERT INTO transaction_lines (transaction_id, account_number, debit_amount, credit_amount) VALUES 
-- (15, 6200, 500, 0),    -- Web hosting expense
-- (15, 1910, 0, 500);    -- Bank payment

-- Direct game sale with Stripe processing
-- INSERT INTO transactions (transaction_date, description, voucher_number) 
-- VALUES ('2024-12-01', 'Game sale - Curling Game', 'V030');
-- INSERT INTO transaction_lines (transaction_id, account_number, debit_amount, credit_amount) VALUES 
-- (30, 1930, 97, 0),     -- Receivable (net after Stripe fee)
-- (30, 6300, 3, 0),      -- Stripe fee (3%)
-- (30, 3001, 0, 100);    -- Gross revenue

-- Home office expenses (portion of rent/electricity)
-- INSERT INTO transactions (transaction_date, description, voucher_number) 
-- VALUES ('2024-11-30', 'Home office costs November', 'V025');
-- INSERT INTO transaction_lines (transaction_id, account_number, debit_amount, credit_amount) VALUES 
-- (25, 5400, 2000, 0),   -- Home office expense (20% of total home costs)
-- (25, 1910, 0, 2000);   -- Bank payment
