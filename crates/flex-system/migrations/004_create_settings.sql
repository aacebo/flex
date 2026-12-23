CREATE TABLE IF NOT EXISTS settings (
    key             TEXT            NOT NULL PRIMARY KEY,
    value           TEXT            NOT NULL CHECK (json_valid(value)),
    created_at      DATETIME        NOT NULL,
    updated_at      DATETIME        NOT NULL
);
