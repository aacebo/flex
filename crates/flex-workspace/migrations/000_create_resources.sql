CREATE TABLE IF NOT EXISTS resources (
    id          TEXT            NOT NULL PRIMARY KEY,
    account_id  TEXT            NOT NULL,
    external_id TEXT            NOT NULL,
    name        TEXT            NOT NULL,
    type        TEXT            NOT NULL,
    properties  TEXT            NOT NULL CHECK (json_valid(properties)),
    created_at  DATETIME        NOT NULL,
    updated_at  DATETIME        NOT NULL,

    UNIQUE (account_id, name),
    UNIQUE (account_id, external_id)
);
