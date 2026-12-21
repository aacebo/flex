use crate::ComposeError;

#[derive(Clone)]
pub struct TaskStorage {
    pool: std::sync::Arc<sqlx::SqlitePool>,
    operations: TaskOperationStorage,
}

impl TaskStorage {
    pub fn new(pool: std::sync::Arc<sqlx::SqlitePool>) -> Self {
        Self {
            pool: pool.clone(),
            operations: TaskOperationStorage::new(pool),
        }
    }

    pub fn operations(&self) -> &TaskOperationStorage {
        &self.operations
    }

    pub async fn get_by_project_id(&self, project_id: uuid::Uuid) -> Result<Vec<TaskRecord>, ComposeError> {
        let records = sqlx::query_as(
            r#"
            SELECT
                id,
                project_id,
                resource_id,
                status,
                message,
                properties,
                created_at,
                updated_at
            FROM tasks
            WHERE project_id = $1
            ORDER BY created_at DESC
            "#,
        )
        .bind(project_id)
        .fetch_all(self.pool.as_ref())
        .await?;

        Ok(records)
    }

    pub async fn get_by_resource_id(&self, resource_id: uuid::Uuid) -> Result<Vec<TaskRecord>, ComposeError> {
        let records = sqlx::query_as(
            r#"
            SELECT
                id,
                project_id,
                resource_id,
                status,
                message,
                properties,
                created_at,
                updated_at
            FROM tasks
            WHERE resource_id = $1
            ORDER BY created_at DESC
            "#,
        )
        .bind(resource_id)
        .fetch_all(self.pool.as_ref())
        .await?;

        Ok(records)
    }

    pub async fn get_by_id(&self, id: uuid::Uuid) -> Result<Option<TaskRecord>, ComposeError> {
        let record = sqlx::query_as(
            r#"
            SELECT
                id,
                project_id,
                resource_id,
                status,
                message,
                properties,
                created_at,
                updated_at
            FROM tasks
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(self.pool.as_ref())
        .await?;

        Ok(record)
    }

    pub async fn create(&self, record: TaskRecord) -> Result<TaskRecord, ComposeError> {
        let record = sqlx::query_as(
            r#"
            INSERT INTO tasks (
                id,
                project_id,
                resource_id,
                status,
                message,
                properties,
                created_at,
                updated_at
            ) VALUES (
                $1,
                $2,
                $3,
                $4,
                $5,
                $6,
                $7,
                $8
            ) RETURNING
                id,
                project_id,
                resource_id,
                status,
                message,
                properties,
                created_at,
                updated_at
            "#,
        )
        .bind(record.id)
        .bind(record.project_id)
        .bind(record.resource_id)
        .bind(record.status)
        .bind(&record.message)
        .bind(serde_json::to_string(&record.properties)?)
        .bind(record.created_at)
        .bind(record.updated_at)
        .fetch_one(self.pool.as_ref())
        .await?;

        Ok(record)
    }

    pub async fn update(&self, record: TaskRecord) -> Result<TaskRecord, ComposeError> {
        let record = sqlx::query_as(
            r#"
            UPDATE tasks SET
                status = $2,
                message = $3,
                properties = $4,
                updated_at = $5
            WHERE id = $1
            RETURNING
                id,
                project_id,
                resource_id,
                status,
                message,
                properties,
                created_at,
                updated_at
            "#,
        )
        .bind(record.id)
        .bind(record.status)
        .bind(&record.message)
        .bind(serde_json::to_string(&record.properties)?)
        .bind(record.updated_at)
        .fetch_one(self.pool.as_ref())
        .await?;

        Ok(record)
    }

    pub async fn delete(&self, id: uuid::Uuid) -> Result<(), ComposeError> {
        sqlx::query(
            r#"
            DELETE FROM tasks
            WHERE id = $1
            "#,
        )
        .bind(id)
        .execute(self.pool.as_ref())
        .await?;

        Ok(())
    }
}

#[derive(Clone)]
pub struct TaskOperationStorage {
    pool: std::sync::Arc<sqlx::SqlitePool>,
}

impl TaskOperationStorage {
    pub fn new(pool: std::sync::Arc<sqlx::SqlitePool>) -> Self {
        Self { pool }
    }

    pub async fn get_by_task_id(&self, task_id: uuid::Uuid) -> Result<Vec<TaskOperationRecord>, ComposeError> {
        let records = sqlx::query_as(
            r#"
            SELECT
                id,
                task_id,
                sequence,
                action,
                status,
                message,
                input,
                output,
                properties,
                created_at,
                updated_at
            FROM task_operations
            WHERE task_id = $1
            ORDER BY sequence ASC
            "#,
        )
        .bind(task_id)
        .fetch_all(self.pool.as_ref())
        .await?;

        Ok(records)
    }

    pub async fn get_by_id(&self, id: uuid::Uuid) -> Result<Option<TaskOperationRecord>, ComposeError> {
        let record = sqlx::query_as(
            r#"
            SELECT
                id,
                task_id,
                sequence,
                action,
                status,
                message,
                input,
                output,
                properties,
                created_at,
                updated_at
            FROM task_operations
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(self.pool.as_ref())
        .await?;

        Ok(record)
    }

    pub async fn create(&self, record: TaskOperationRecord) -> Result<TaskOperationRecord, ComposeError> {
        let record = sqlx::query_as(
            r#"
            INSERT INTO task_operations (
                id,
                task_id,
                sequence,
                action,
                status,
                message,
                input,
                output,
                properties,
                created_at,
                updated_at
            ) VALUES (
                $1,
                $2,
                $3,
                $4,
                $5,
                $6,
                $7,
                $8,
                $9,
                $10,
                $11
            ) RETURNING
                id,
                task_id,
                sequence,
                action,
                status,
                message,
                input,
                output,
                properties,
                created_at,
                updated_at
            "#,
        )
        .bind(record.id)
        .bind(record.task_id)
        .bind(record.sequence)
        .bind(record.action)
        .bind(record.status)
        .bind(&record.message)
        .bind(&record.input)
        .bind(&record.output)
        .bind(serde_json::to_string(&record.properties)?)
        .bind(record.created_at)
        .bind(record.updated_at)
        .fetch_one(self.pool.as_ref())
        .await?;

        Ok(record)
    }

    pub async fn update(&self, mut record: TaskOperationRecord) -> Result<TaskOperationRecord, ComposeError> {
        record.updated_at = time::OffsetDateTime::now_utc();
        let record = sqlx::query_as(
            r#"
            UPDATE task_operations SET
                status = $2,
                message = $3,
                input = $4,
                output = $5,
                properties = $6,
                updated_at = $7
            WHERE id = $1
            RETURNING
                id,
                task_id,
                sequence,
                action,
                status,
                message,
                input,
                output,
                properties,
                created_at,
                updated_at
            "#,
        )
        .bind(record.id)
        .bind(record.status)
        .bind(&record.message)
        .bind(&record.input)
        .bind(&record.output)
        .bind(serde_json::to_string(&record.properties)?)
        .bind(record.updated_at)
        .fetch_one(self.pool.as_ref())
        .await?;

        Ok(record)
    }

    pub async fn delete(&self, id: uuid::Uuid) -> Result<(), ComposeError> {
        sqlx::query(
            r#"
            DELETE FROM task_operations
            WHERE id = $1
            "#,
        )
        .bind(id)
        .execute(self.pool.as_ref())
        .await?;

        Ok(())
    }
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct TaskRecord {
    pub id: uuid::Uuid,
    pub project_id: uuid::Uuid,
    pub resource_id: Option<uuid::Uuid>,
    pub status: TaskStatus,
    pub message: Option<String>,
    #[sqlx(json)]
    pub properties: serde_json::Map<String, serde_json::Value>,
    pub created_at: time::OffsetDateTime,
    pub updated_at: time::OffsetDateTime,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct TaskOperationRecord {
    pub id: uuid::Uuid,
    pub task_id: uuid::Uuid,
    pub sequence: i64,
    pub action: TaskAction,
    pub status: TaskStatus,
    pub message: Option<String>,
    #[sqlx(json)]
    pub input: Option<serde_json::Value>,
    #[sqlx(json)]
    pub output: Option<serde_json::Value>,
    #[sqlx(json)]
    pub properties: serde_json::Map<String, serde_json::Value>,
    pub created_at: time::OffsetDateTime,
    pub updated_at: time::OffsetDateTime,
}

#[derive(Debug, Copy, Clone, sqlx::Type, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskAction {
    Create,
    Update,
    Delete,
}

#[derive(Debug, Copy, Clone, sqlx::Type, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    Running,
    Failed,
    Completed,
}
