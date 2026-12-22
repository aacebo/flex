CREATE TABLE IF NOT EXISTS extensions (
    project_id  TEXT            NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    name        TEXT            NOT NULL,
    properties  TEXT            NOT NULL CHECK (json_valid(properties)),
    created_at  DATETIME        NOT NULL,
    updated_at  DATETIME        NOT NULL,

    PRIMARY KEY (project_id, name)
);
