-- SQLite schema for accounting-backend-sqlite
-- Version: 1 (initial relational schema: settings, accounts, fiscal_years,
-- vouchers, voucher_lines, drafts, draft_lines, audit_events)
--
-- Applied exactly once by migrate.rs, which records it in schema_migrations.
-- Plain CREATE (not IF NOT EXISTS): applying it twice must fail loudly.
-- Connection PRAGMAs (foreign_keys=ON, journal_mode=WAL, synchronous=FULL,
-- busy_timeout) are set per connection in lib.rs::connect_options:
-- PRAGMA foreign_keys is per-connection and a no-op inside a transaction.
-- Conventions: amounts INTEGER öre; dates TEXT 'YYYY-MM-DD'; timestamps TEXT
-- RFC 3339 UTC with nanoseconds (fixed-width 9 fractional digits) and 'Z'; ids TEXT hyphenated lowercase UUID;
-- enums TEXT serde variant names, except accounts.vat_box: INTEGER box code.

CREATE TABLE settings (
    id             INTEGER PRIMARY KEY CHECK (id = 1),
    name           TEXT NOT NULL,
    org_number     TEXT NOT NULL,
    vat_period     TEXT,            -- NULL = momsbefriad
    locked_through TEXT,
    default_series TEXT NOT NULL
);

CREATE TABLE accounts (
    number   INTEGER PRIMARY KEY CHECK (number BETWEEN 1000 AND 8999),
    name     TEXT NOT NULL,
    sru_code INTEGER CHECK (sru_code IS NULL OR sru_code BETWEEN 1000 AND 9999),
    vat_box  INTEGER CHECK (vat_box IS NULL OR vat_box BETWEEN 5 AND 62),  -- MomsRuta::code()
    active   INTEGER NOT NULL DEFAULT 1 CHECK (active IN (0, 1))
);

CREATE TABLE fiscal_years (
    id         TEXT PRIMARY KEY,
    start_date TEXT NOT NULL UNIQUE,
    end_date   TEXT NOT NULL,
    status     TEXT NOT NULL CHECK (status IN ('Open', 'Closed')),
    CHECK (end_date >= start_date)  -- a one-day first year (start == end) is valid
);

CREATE TABLE vouchers (
    id             TEXT PRIMARY KEY,
    fiscal_year_id TEXT NOT NULL,
    series         TEXT NOT NULL,
    seq            INTEGER NOT NULL CHECK (seq >= 1),
    date           TEXT NOT NULL,
    registered_at  TEXT NOT NULL,
    description    TEXT NOT NULL,
    underlag_json  TEXT NOT NULL DEFAULT '[]',
    storno_of      TEXT UNIQUE,
    stornoed_by    TEXT UNIQUE,
    posted_by      TEXT NOT NULL,
    UNIQUE (fiscal_year_id, series, seq),
    CHECK (storno_of IS NULL OR storno_of <> id),
    FOREIGN KEY (fiscal_year_id) REFERENCES fiscal_years(id) ON DELETE RESTRICT,
    FOREIGN KEY (storno_of) REFERENCES vouchers(id) ON DELETE RESTRICT,
    FOREIGN KEY (stornoed_by) REFERENCES vouchers(id) ON DELETE RESTRICT
);

CREATE TABLE voucher_lines (
    voucher_id  TEXT NOT NULL,
    position    INTEGER NOT NULL CHECK (position >= 0),
    account     INTEGER NOT NULL,
    debit_ore   INTEGER NOT NULL DEFAULT 0 CHECK (debit_ore >= 0),
    credit_ore  INTEGER NOT NULL DEFAULT 0 CHECK (credit_ore >= 0),
    description TEXT,
    vat_code    TEXT,
    PRIMARY KEY (voucher_id, position),
    CHECK (debit_ore = 0 OR credit_ore = 0),
    CHECK (debit_ore + credit_ore > 0),
    FOREIGN KEY (voucher_id) REFERENCES vouchers(id) ON DELETE RESTRICT,
    FOREIGN KEY (account) REFERENCES accounts(number) ON DELETE RESTRICT
);

CREATE TABLE drafts (
    id            TEXT PRIMARY KEY,
    series        TEXT NOT NULL,
    date          TEXT NOT NULL,
    description   TEXT NOT NULL,
    underlag_json TEXT NOT NULL DEFAULT '[]',
    created_at    TEXT NOT NULL,
    storno_of     TEXT,
    FOREIGN KEY (storno_of) REFERENCES vouchers(id) ON DELETE RESTRICT
);

-- No amount CHECKs and no account FK: a draft is work in progress and is
-- validated only at post; rejecting a save would lose the user's input.
CREATE TABLE draft_lines (
    draft_id    TEXT NOT NULL,
    position    INTEGER NOT NULL CHECK (position >= 0),
    account     INTEGER NOT NULL,
    debit_ore   INTEGER NOT NULL DEFAULT 0,
    credit_ore  INTEGER NOT NULL DEFAULT 0,
    description TEXT,
    vat_code    TEXT,
    PRIMARY KEY (draft_id, position),
    FOREIGN KEY (draft_id) REFERENCES drafts(id) ON DELETE CASCADE
);

CREATE TABLE audit_events (
    seq          INTEGER PRIMARY KEY AUTOINCREMENT,
    id           TEXT NOT NULL UNIQUE,
    at           TEXT NOT NULL,
    actor        TEXT NOT NULL,
    kind         TEXT NOT NULL,
    payload_json TEXT NOT NULL
);

CREATE INDEX idx_vouchers_date ON vouchers(date);
CREATE INDEX idx_voucher_lines_account ON voucher_lines(account);
CREATE INDEX idx_drafts_date ON drafts(date);
CREATE INDEX idx_audit_events_at ON audit_events(at);

-- Posted vouchers are immutable; the one permitted update sets stornoed_by once.
CREATE TRIGGER vouchers_no_delete BEFORE DELETE ON vouchers
BEGIN SELECT RAISE(ABORT, 'posted vouchers cannot be deleted'); END;

CREATE TRIGGER vouchers_update_only_stornoed_by_once BEFORE UPDATE ON vouchers
WHEN OLD.stornoed_by IS NOT NULL
  OR NEW.stornoed_by IS NULL
  OR NEW.id IS NOT OLD.id
  OR NEW.fiscal_year_id IS NOT OLD.fiscal_year_id
  OR NEW.series IS NOT OLD.series
  OR NEW.seq IS NOT OLD.seq
  OR NEW.date IS NOT OLD.date
  OR NEW.registered_at IS NOT OLD.registered_at
  OR NEW.description IS NOT OLD.description
  OR NEW.underlag_json IS NOT OLD.underlag_json
  OR NEW.storno_of IS NOT OLD.storno_of
  OR NEW.posted_by IS NOT OLD.posted_by
BEGIN SELECT RAISE(ABORT, 'posted vouchers are immutable except setting stornoed_by once'); END;

CREATE TRIGGER voucher_lines_no_update BEFORE UPDATE ON voucher_lines
BEGIN SELECT RAISE(ABORT, 'posted voucher lines are immutable'); END;

CREATE TRIGGER voucher_lines_no_delete BEFORE DELETE ON voucher_lines
BEGIN SELECT RAISE(ABORT, 'posted voucher lines cannot be deleted'); END;

CREATE TRIGGER audit_events_no_update BEFORE UPDATE ON audit_events
BEGIN SELECT RAISE(ABORT, 'audit events are append-only'); END;

CREATE TRIGGER audit_events_no_delete BEFORE DELETE ON audit_events
BEGIN SELECT RAISE(ABORT, 'audit events are append-only'); END;

CREATE TRIGGER fiscal_years_only_close BEFORE UPDATE ON fiscal_years
WHEN OLD.status = 'Closed'
  OR NEW.id IS NOT OLD.id
  OR NEW.start_date IS NOT OLD.start_date
  OR NEW.end_date IS NOT OLD.end_date
BEGIN SELECT RAISE(ABORT, 'a fiscal year can only change Open -> Closed, once'); END;
