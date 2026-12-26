CREATE TABLE IF NOT EXISTS tokens (
    id              TEXT            NOT NULL PRIMARY KEY,
    tenant_id       TEXT            NOT NULL,
    account_id      TEXT            NOT NULL,
    client_id       TEXT            NOT NULL,
    audience        TEXT            NOT NULL,
    scopes          TEXT            NOT NULL CHECK (json_valid(scopes) AND json_type(scopes) = 'array'),
    access_token    TEXT            NOT NULL,
    refresh_token   TEXT,
    expires_at      DATETIME,
    created_at      DATETIME        NOT NULL,
    updated_at      DATETIME        NOT NULL,

    FOREIGN KEY (tenant_id, account_id)
        REFERENCES tenants_accounts(tenant_id, account_id)
        ON DELETE CASCADE
);
