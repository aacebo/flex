CREATE TABLE IF NOT EXISTS resources (
    id          TEXT            PRIMARY KEY,
    project_id  TEXT            NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    source      TEXT            NOT NULL REFERENCES extensions(name) ON DELETE CASCADE,
    name        TEXT            NOT NULL,
    type        TEXT            NOT NULL,
    properties  TEXT            NOT NULL CHECK (json_valid(properties)),
    created_at  DATETIME        NOT NULL,
    updated_at  DATETIME        NOT NULL,

    UNIQUE (project_id, name)
);
