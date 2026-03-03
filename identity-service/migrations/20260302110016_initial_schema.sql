CREATE TABLE merchants (
    id UUID PRIMARY KEY,
    legal_name TEXT NOT NULL,
    country_code TEXT NOT NULL,
    public_key BYTEA NOT NULL,
    key_version INT NOT NULL,
    status TEXT NOT NULL,
    created_at TIMESTAMP NOT NULL,
    updated_at TIMESTAMP NOT NULL
);
CREATE TABLE master_keys (
    id SERIAL PRIMARY KEY,
    rmk BYTEA NOT NULL,
    version INT NOT NULL UNIQUE,
    created_at TIMESTAMP NOT NULL,
    status TEXT NOT NULL
);
CREATE TABLE merchant_keys (
    id UUID PRIMARY KEY,
    merchant_id UUID NOT NULL REFERENCES merchants(id) ON DELETE CASCADE,
    encrypted_private_key BYTEA NOT NULL,
    encrypted_dek BYTEA NOT NULL,
    dek_nonce BYTEA NOT NULL,
    private_key_nonce BYTEA NOT NULL,
    key_version INT NOT NULL,
    rmk_version INT NOT NULL REFERENCES master_keys(version) ON UPDATE CASCADE,
    created_at TIMESTAMP NOT NULL
);
CREATE TABLE credentials (
    id UUID PRIMARY KEY,
    merchant_id UUID NOT NULL REFERENCES merchants(id) ON DELETE CASCADE,
    credential_type TEXT NOT NULL,
    payload JSONB NOT NULL,
    signature BYTEA NOT NULL,
    key_version INT NOT NULL,
    issued_at TIMESTAMP NOT NULL,
    expires_at TIMESTAMP NOT NULL,
    revoked BOOLEAN DEFAULT FALSE
);
CREATE TABLE revocations (
    credential_id UUID PRIMARY KEY NOT NULL REFERENCES credentials(id) ON DELETE CASCADE,
    revoked_at TIMESTAMP NOT NULL,
    reason TEXT
);