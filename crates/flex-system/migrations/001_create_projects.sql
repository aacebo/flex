CREATE TABLE IF NOT EXISTS projects (
    id              TEXT            NOT NULL PRIMARY KEY,
    path            TEXT            NOT NULL UNIQUE,
    name            TEXT            NOT NULL,
    version         TEXT            NOT NULL,
    storage         TEXT            NOT NULL,
    properties      TEXT            NOT NULL CHECK (json_valid(properties)),
    created_at      DATETIME        NOT NULL,
    updated_at      DATETIME        NOT NULL
);
