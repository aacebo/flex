CREATE TABLE IF NOT EXISTS logs (
    id          TEXT            PRIMARY KEY,
    project_id  TEXT            NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    resource_id TEXT            REFERENCES resources(id) ON DELETE CASCADE,
    task_id     TEXT            REFERENCES tasks(id) ON DELETE CASCADE,
    level       TEXT            NOT NULL, -- info, warn, error, debug
    message     TEXT            NOT NULL,
    properties  TEXT            NOT NULL CHECK (json_valid(properties)),
    created_at  DATETIME        NOT NULL
);
