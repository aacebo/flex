CREATE TABLE IF NOT EXISTS accounts (
    id              TEXT            NOT NULL PRIMARY KEY,
    external_id     TEXT            NOT NULL,
    provider        TEXT            NOT NULL, -- azure, gcloud, aws, etc...
    name            TEXT            NOT NULL,
    url             TEXT,
    properties      TEXT            NOT NULL CHECK (json_valid(properties)),
    created_at      DATETIME        NOT NULL,
    updated_at      DATETIME        NOT NULL,

    UNIQUE (external_id, provider)
);

CREATE TABLE IF NOT EXISTS tenants_accounts (
    tenant_id       TEXT            NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    account_id      TEXT            NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    external_id     TEXT,
    properties      TEXT            NOT NULL CHECK (json_valid(properties)),
    created_at      DATETIME        NOT NULL,

    PRIMARY KEY (tenant_id, account_id)
);
