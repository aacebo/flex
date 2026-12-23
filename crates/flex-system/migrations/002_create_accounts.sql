CREATE TABLE IF NOT EXISTS accounts (
    id              TEXT            NOT NULL PRIMARY KEY,
    tenant_id       TEXT            NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    external_id     TEXT            NOT NULL,
    name            TEXT            NOT NULL,
    url             TEXT,
    properties      TEXT            NOT NULL CHECK (json_valid(properties)),
    created_at      DATETIME        NOT NULL,
    updated_at      DATETIME        NOT NULL,

    UNIQUE (tenant_id, external_id)
);
