CREATE TABLE IF NOT EXISTS tasks (
    id          TEXT            PRIMARY KEY,
    project_id  TEXT            NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    resource_id TEXT            REFERENCES resources(id) ON DELETE CASCADE,
    status      TEXT            NOT NULL, -- running, failed, completed
    message     TEXT,
    properties  TEXT            NOT NULL CHECK (json_valid(properties)),
    created_at  DATETIME        NOT NULL,
    updated_at  DATETIME        NOT NULL
);

CREATE TABLE IF NOT EXISTS task_operations (
    id          TEXT            PRIMARY KEY,
    task_id     TEXT            NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    sequence    INTEGER         NOT NULL,
    action      TEXT            NOT NULL, -- create/update/delete
    status      TEXT            NOT NULL, -- running, failed, completed
    message     TEXT,
    input       TEXT            CHECK (json_valid(input)),
    output      TEXT            CHECK (json_valid(output)),
    properties  TEXT            NOT NULL CHECK (json_valid(properties)),
    created_at  DATETIME        NOT NULL,
    updated_at  DATETIME        NOT NULL
);
