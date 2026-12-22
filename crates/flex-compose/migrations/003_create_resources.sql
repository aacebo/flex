CREATE TABLE IF NOT EXISTS resources (
    id          TEXT            PRIMARY KEY,
    tenant_id   TEXT            NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    project_id  TEXT            NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    source      TEXT            NOT NULL,
    name        TEXT            NOT NULL,
    type        TEXT            NOT NULL,
    properties  TEXT            NOT NULL CHECK (json_valid(properties)),
    created_at  DATETIME        NOT NULL,
    updated_at  DATETIME        NOT NULL,

    UNIQUE (project_id, name),
    FOREIGN KEY (project_id, source)
        REFERENCES extensions(project_id, name)
        ON DELETE CASCADE
);
