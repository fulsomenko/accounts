-- Swedish Accounting System Schema for Memes Studio AB
-- Compliant with Bokföringslagen (Swedish Accounting Act)
-- Migration 001: Initial Schema (Idempotent)

-- Chart of Accounts based on BAS (Bas Account Standard)
CREATE TABLE IF NOT EXISTS accounts (
    account_number INTEGER PRIMARY KEY,
    account_name VARCHAR(100) NOT NULL,
    account_type VARCHAR(20) NOT NULL CHECK (account_type IN ('asset', 'liability', 'equity', 'revenue', 'expense')),
    account_group VARCHAR(50),
    vat_code VARCHAR(10),
    is_active BOOLEAN DEFAULT true,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- Transaction headers (Grundbok entries)
CREATE TABLE IF NOT EXISTS transactions (
    transaction_id SERIAL PRIMARY KEY,
    transaction_date DATE NOT NULL,
    description VARCHAR(200) NOT NULL,
    voucher_number VARCHAR(20) UNIQUE NOT NULL,
    reference VARCHAR(100),
    status VARCHAR(20) DEFAULT 'draft' CHECK (status IN ('draft', 'pending', 'posted', 'reversed')),
    created_by VARCHAR(50) DEFAULT 'system',
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    modified_by VARCHAR(50),
    modified_at TIMESTAMP,
    is_reversed BOOLEAN DEFAULT false,
    reversed_by_transaction_id INTEGER
);

-- Transaction lines (Huvudbok entries)
CREATE TABLE IF NOT EXISTS transaction_lines (
    line_id SERIAL PRIMARY KEY,
    transaction_id INTEGER REFERENCES transactions(transaction_id) ON DELETE CASCADE,
    account_number INTEGER REFERENCES accounts(account_number),
    description VARCHAR(200),
    debit_amount DECIMAL(12,2) DEFAULT 0 CHECK (debit_amount >= 0),
    credit_amount DECIMAL(12,2) DEFAULT 0 CHECK (credit_amount >= 0),
    vat_amount DECIMAL(12,2) DEFAULT 0,
    vat_rate DECIMAL(5,2) DEFAULT 0,
    cost_center VARCHAR(50),
    project_code VARCHAR(50),
    currency VARCHAR(3) DEFAULT 'SEK',
    exchange_rate DECIMAL(12,6) DEFAULT 1.0,
    line_order INTEGER DEFAULT 0,
    CONSTRAINT debit_or_credit CHECK (
        (debit_amount > 0 AND credit_amount = 0) OR
        (credit_amount > 0 AND debit_amount = 0) OR
        (debit_amount = 0 AND credit_amount = 0)
    )
);

-- Supporting documents (Verifikationer)
CREATE TABLE IF NOT EXISTS vouchers (
    voucher_id SERIAL PRIMARY KEY,
    transaction_id INTEGER REFERENCES transactions(transaction_id),
    file_name VARCHAR(255),
    file_path VARCHAR(500),
    file_type VARCHAR(50),
    upload_date TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    file_size INTEGER,
    notes TEXT
);

-- Asset register (Inventarieförteckning)
CREATE TABLE IF NOT EXISTS assets (
    asset_id SERIAL PRIMARY KEY,
    asset_name VARCHAR(100) NOT NULL,
    asset_category VARCHAR(50),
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
CREATE TABLE IF NOT EXISTS vat_periods (
    period_id SERIAL PRIMARY KEY,
    period_start DATE NOT NULL,
    period_end DATE NOT NULL,
    vat_payable DECIMAL(12,2) DEFAULT 0,
    vat_deductible DECIMAL(12,2) DEFAULT 0,
    net_vat DECIMAL(12,2) DEFAULT 0,
    submitted_date DATE,
    status VARCHAR(20) DEFAULT 'draft' CHECK (status IN ('draft', 'submitted', 'paid'))
);

-- Customer/Supplier register
CREATE TABLE IF NOT EXISTS contacts (
    contact_id SERIAL PRIMARY KEY,
    contact_type VARCHAR(20) CHECK (contact_type IN ('customer', 'supplier', 'both')),
    name VARCHAR(100) NOT NULL,
    org_number VARCHAR(20),
    vat_number VARCHAR(30),
    address TEXT,
    email VARCHAR(100),
    phone VARCHAR(20),
    payment_terms INTEGER DEFAULT 30,
    is_active BOOLEAN DEFAULT true,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- Bank accounts
CREATE TABLE IF NOT EXISTS bank_accounts (
    account_id SERIAL PRIMARY KEY,
    bank_name VARCHAR(50) NOT NULL,
    account_number VARCHAR(30) NOT NULL,
    account_name VARCHAR(100),
    currency VARCHAR(3) DEFAULT 'SEK',
    ledger_account INTEGER REFERENCES accounts(account_number),
    is_active BOOLEAN DEFAULT true
);

-- Bank transactions (for reconciliation)
CREATE TABLE IF NOT EXISTS bank_transactions (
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

-- Ledger account balances (for efficient balance queries)
CREATE TABLE IF NOT EXISTS account_balances (
    account_number INTEGER PRIMARY KEY REFERENCES accounts(account_number),
    current_balance DECIMAL(12,2) DEFAULT 0,
    ytd_debit_total DECIMAL(12,2) DEFAULT 0,
    ytd_credit_total DECIMAL(12,2) DEFAULT 0,
    opening_balance DECIMAL(12,2) DEFAULT 0,
    last_transaction_date DATE,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- Create indexes for performance (IF NOT EXISTS)
CREATE INDEX IF NOT EXISTS idx_transactions_date ON transactions(transaction_date);
CREATE INDEX IF NOT EXISTS idx_transactions_voucher ON transactions(voucher_number);
CREATE INDEX IF NOT EXISTS idx_transactions_status ON transactions(status);
CREATE INDEX IF NOT EXISTS idx_transaction_lines_account ON transaction_lines(account_number);
CREATE INDEX IF NOT EXISTS idx_transaction_lines_transaction ON transaction_lines(transaction_id);
CREATE INDEX IF NOT EXISTS idx_bank_transactions_date ON bank_transactions(transaction_date);
CREATE INDEX IF NOT EXISTS idx_bank_transactions_reconciled ON bank_transactions(reconciled_transaction_id);

-- Views for common reports (CREATE OR REPLACE for idempotency)

-- Trial Balance (Provsaldo)
CREATE OR REPLACE VIEW trial_balance AS
SELECT
    a.account_number,
    a.account_name,
    a.account_type,
    COALESCE(SUM(tl.debit_amount), 0) AS total_debit,
    COALESCE(SUM(tl.credit_amount), 0) AS total_credit,
    COALESCE(SUM(tl.debit_amount), 0) - COALESCE(SUM(tl.credit_amount), 0) AS balance
FROM accounts a
LEFT JOIN transaction_lines tl ON a.account_number = tl.account_number
LEFT JOIN transactions t ON tl.transaction_id = t.transaction_id AND t.status = 'posted'
WHERE a.is_active = true
GROUP BY a.account_number, a.account_name, a.account_type
ORDER BY a.account_number;

-- Income Statement accounts (Resultaträkning)
CREATE OR REPLACE VIEW income_statement AS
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
LEFT JOIN transactions t ON tl.transaction_id = t.transaction_id AND t.status = 'posted'
WHERE a.account_type IN ('revenue', 'expense')
    AND a.is_active = true
GROUP BY a.account_number, a.account_name, a.account_group, a.account_type
ORDER BY a.account_number;

-- Balance Sheet accounts (Balansräkning)
CREATE OR REPLACE VIEW balance_sheet AS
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
LEFT JOIN transactions t ON tl.transaction_id = t.transaction_id AND t.status = 'posted'
WHERE a.account_type IN ('asset', 'liability', 'equity')
    AND a.is_active = true
GROUP BY a.account_number, a.account_name, a.account_group, a.account_type
ORDER BY a.account_number;

-- Unreconciled bank transactions
CREATE OR REPLACE VIEW unreconciled_bank_transactions AS
SELECT
    bt.*,
    ba.bank_name,
    ba.account_name
FROM bank_transactions bt
JOIN bank_accounts ba ON bt.bank_account_id = ba.account_id
WHERE bt.reconciled_transaction_id IS NULL
ORDER BY bt.transaction_date DESC;

-- Insert standard Swedish chart of accounts (BAS-kontoplan) with ON CONFLICT
-- ASSETS (1000-1999)
INSERT INTO accounts (account_number, account_name, account_type, account_group) VALUES
(1010, 'Development Costs', 'asset', 'Intangible assets'),
(1020, 'Patents and Licenses', 'asset', 'Intangible assets'),
(1030, 'Leasehold Rights', 'asset', 'Intangible assets'),
(1040, 'Trademarks', 'asset', 'Intangible assets'),
(1050, 'Goodwill', 'asset', 'Intangible assets'),
(1220, 'Equipment and Tools', 'asset', 'Equipment'),
(1500, 'Datorer', 'asset', 'Equipment'),
(1510, 'Accounts Receivable', 'asset', 'Receivables'),
(1630, 'Tax Account', 'asset', 'Receivables'),
(1650, 'VAT Receivable', 'asset', 'VAT'),
(1910, 'Cash', 'asset', 'Bank accounts'),
(1920, 'Plusgiro', 'asset', 'Bank accounts'),
(1930, 'Bank Account', 'asset', 'Bank accounts'),
(1940, 'Övriga fordringar', 'asset', 'Receivables')
ON CONFLICT (account_number) DO NOTHING;

-- EQUITY (2000-2099)
INSERT INTO accounts (account_number, account_name, account_type, account_group) VALUES
(2010, 'Share Capital', 'equity', 'Share capital'),
(2018, 'Reserve Fund', 'equity', 'Reserves'),
(2081, 'Leverantörsskulder', 'liability', 'Payables'),
(2091, 'Retained Earnings', 'equity', 'Retained earnings'),
(2098, 'Övriga kortfristiga skulder', 'liability', 'Payables'),
(2099, 'Current Year Result', 'equity', 'Retained earnings'),
(2399, 'Aktiekapital', 'equity', 'Share capital')
ON CONFLICT (account_number) DO NOTHING;

-- LIABILITIES (2100-2999)
INSERT INTO accounts (account_number, account_name, account_type, account_group) VALUES
(2440, 'Accounts Payable', 'liability', 'Payables'),
(2510, 'Short-term Bank Debt', 'liability', 'Short-term debt'),
(2610, 'Tax Liabilities', 'liability', 'Tax liabilities'),
(2611, 'Utgående moms 12%', 'liability', 'VAT'),
(2612, 'Utgående moms 6%', 'liability', 'VAT'),
(2620, 'Payroll Tax', 'liability', 'Tax liabilities'),
(2630, 'VAT Payable', 'liability', 'VAT'),
(2640, 'Ingående moms', 'asset', 'VAT')
ON CONFLICT (account_number) DO NOTHING;

-- REVENUE (3000-3999)
INSERT INTO accounts (account_number, account_name, account_type, account_group) VALUES
(3000, 'Försäljning spel - Sverige', 'revenue', 'Game sales'),
(3001, 'Sales of Goods - Sweden', 'revenue', 'Game sales'),
(3002, 'Sales of Goods - EU', 'revenue', 'Game sales'),
(3003, 'Sales of Goods - Export', 'revenue', 'Game sales'),
(3051, 'Sales of Services - Sweden', 'revenue', 'Services'),
(3052, 'Sales of Services - EU', 'revenue', 'Services'),
(3100, 'Konsulttjänster', 'revenue', 'Services'),
(3740, 'Öres- och kronutjämning', 'revenue', 'Other')
ON CONFLICT (account_number) DO NOTHING;

-- EXPENSES (4000-8999)
INSERT INTO accounts (account_number, account_name, account_type, account_group) VALUES
(4000, 'Purchase of Goods', 'expense', 'Development costs'),
(5010, 'Lokalhyra', 'expense', 'Premises'),
(5410, 'Consumable Supplies', 'expense', 'Office supplies'),
(5460, 'Förbrukningsinventarier', 'expense', 'Office supplies'),
(6000, 'Kontorsmaterial', 'expense', 'Office'),
(6100, 'Telefon', 'expense', 'Communication'),
(6110, 'Office Supplies', 'expense', 'Office'),
(6212, 'Telephone', 'expense', 'Communication'),
(6250, 'Travel Expenses', 'expense', 'Communication'),
(6300, 'Equipment Purchases', 'expense', 'IT'),
(6330, 'Consulting Services', 'expense', 'Professional services'),
(6340, 'Legal Services', 'expense', 'Professional services'),
(6350, 'Accounting Services', 'expense', 'Professional services'),
(6420, 'Business Entertainment', 'expense', 'Entertainment'),
(6540, 'IT-tjänster', 'expense', 'IT'),
(6570, 'Bank Charges', 'expense', 'Finance'),
(6590, 'Other External Costs', 'expense', 'Other'),
(6911, 'Rent', 'expense', 'Premises'),
(6970, 'Other Facility Costs', 'expense', 'Premises'),
(7010, 'Employee Salaries', 'expense', 'Personnel'),
(7220, 'Bokföringskostnader', 'expense', 'Administration'),
(7281, 'Bankkostnader', 'expense', 'Finance'),
(7510, 'Employer Contributions', 'expense', 'Personnel'),
(7832, 'Avskrivning inventarier', 'expense', 'Depreciation'),
(8310, 'Loss on Asset Disposal', 'expense', 'Financial'),
(8410, 'Interest Expenses', 'expense', 'Financial'),
(8910, 'Income Tax', 'expense', 'Tax'),
(8999, 'Övriga finansiella kostnader', 'expense', 'Financial costs')
ON CONFLICT (account_number) DO NOTHING;

-- Initialize account_balances for all accounts
INSERT INTO account_balances (account_number, current_balance, ytd_debit_total, ytd_credit_total)
SELECT account_number, 0, 0, 0 FROM accounts
ON CONFLICT (account_number) DO NOTHING;
