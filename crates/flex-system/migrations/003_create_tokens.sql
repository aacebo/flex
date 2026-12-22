CREATE TABLE IF NOT EXISTS tokens (
    id              TEXT            PRIMARY KEY,
    account_id      TEXT            NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    client_id       TEXT            NOT NULL,
    audience        TEXT            NOT NULL,
    scopes          TEXT            NOT NULL CHECK (json_valid(scopes) AND json_type(scopes) = 'array'),
    access_token    TEXT            NOT NULL,
    refresh_token   TEXT,
    expires_at      DATETIME        NOT NULL,
    created_at      DATETIME        NOT NULL,
    updated_at      DATETIME        NOT NULL
);
