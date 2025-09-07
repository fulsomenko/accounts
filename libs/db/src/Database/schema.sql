CREATE TABLE IF NOT EXISTS devices (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    url VARCHAR(500) NOT NULL UNIQUE,
    created_at TIMESTAMPTZ DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS diagnostics (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    device_id UUID REFERENCES devices(id),
    hw VARCHAR(255),
    fw VARCHAR(255),
    sw VARCHAR(255),
    status BOOLEAN NOT NULL,
    checksum VARCHAR(255),
    logged_at TIMESTAMPTZ DEFAULT NOW()
);
