CREATE TABLE IF NOT EXISTS resources (
    id          TEXT            PRIMARY KEY,
    tenant_id   TEXT            NOT NULL,
    name        TEXT            NOT NULL,
    type        TEXT            NOT NULL,
    properties  TEXT            NOT NULL CHECK (json_valid(properties)),
    created_at  DATETIME        NOT NULL,
    updated_at  DATETIME        NOT NULL,

    UNIQUE (tenant_id, name)
);
