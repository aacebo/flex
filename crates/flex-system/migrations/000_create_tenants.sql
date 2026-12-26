CREATE TABLE IF NOT EXISTS tenants (
    id          TEXT            NOT NULL PRIMARY KEY,
    external_id TEXT            NOT NULL,
    provider    TEXT            NOT NULL, -- azure, gcloud, aws, etc...
    name        TEXT            NOT NULL,
    domain      TEXT,
    properties  TEXT            NOT NULL CHECK (json_valid(properties)),
    created_at  DATETIME        NOT NULL,
    updated_at  DATETIME        NOT NULL,

    UNIQUE (external_id, provider)
);
