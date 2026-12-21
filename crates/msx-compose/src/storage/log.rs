use crate::ComposeError;

#[derive(Clone)]
pub struct LogStorage {
    pool: std::sync::Arc<sqlx::SqlitePool>,
}

impl LogStorage {
    pub fn new(pool: std::sync::Arc<sqlx::SqlitePool>) -> Self {
        Self { pool }
    }

    pub async fn get_by_project_id(&self, project_id: uuid::Uuid) -> Result<Vec<LogRecord>, ComposeError> {
        let records = sqlx::query_as(
            r#"
            SELECT
                id,
                project_id,
                resource_id,
                task_id,
                level,
                message,
                properties,
                created_at
            FROM logs
            WHERE project_id = $1
            ORDER BY created_at DESC
            "#,
        )
        .bind(project_id)
        .fetch_all(self.pool.as_ref())
        .await?;

        Ok(records)
    }

    pub async fn get_by_resource_id(&self, resource_id: uuid::Uuid) -> Result<Vec<LogRecord>, ComposeError> {
        let records = sqlx::query_as(
            r#"
            SELECT
                id,
                project_id,
                resource_id,
                task_id,
                level,
                message,
                properties,
                created_at
            FROM logs
            WHERE resource_id = $1
            ORDER BY created_at DESC
            "#,
        )
        .bind(resource_id)
        .fetch_all(self.pool.as_ref())
        .await?;

        Ok(records)
    }

    pub async fn get_by_task_id(&self, task_id: uuid::Uuid) -> Result<Vec<LogRecord>, ComposeError> {
        let records = sqlx::query_as(
            r#"
            SELECT
                id,
                project_id,
                resource_id,
                task_id,
                level,
                message,
                properties,
                created_at
            FROM logs
            WHERE task_id = $1
            ORDER BY created_at DESC
            "#,
        )
        .bind(task_id)
        .fetch_all(self.pool.as_ref())
        .await?;

        Ok(records)
    }

    pub async fn get_by_id(&self, id: uuid::Uuid) -> Result<Option<LogRecord>, ComposeError> {
        let record = sqlx::query_as(
            r#"
            SELECT
                id,
                project_id,
                resource_id,
                task_id,
                level,
                message,
                properties,
                created_at
            FROM logs
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(self.pool.as_ref())
        .await?;

        Ok(record)
    }

    pub async fn create(&self, record: LogRecord) -> Result<LogRecord, ComposeError> {
        let record = sqlx::query_as(
            r#"
            INSERT INTO logs (
                id,
                project_id,
                resource_id,
                task_id,
                level,
                message,
                properties,
                created_at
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
                task_id,
                level,
                message,
                properties,
                created_at
            "#,
        )
        .bind(record.id)
        .bind(record.project_id)
        .bind(record.resource_id)
        .bind(record.task_id)
        .bind(record.level)
        .bind(&record.message)
        .bind(serde_json::to_string(&record.properties)?)
        .bind(record.created_at)
        .fetch_one(self.pool.as_ref())
        .await?;

        Ok(record)
    }
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct LogRecord {
    pub id: uuid::Uuid,
    pub project_id: uuid::Uuid,
    pub resource_id: Option<uuid::Uuid>,
    pub task_id: Option<uuid::Uuid>,
    pub level: LogLevel,
    pub message: String,
    #[sqlx(json)]
    pub properties: serde_json::Map<String, serde_json::Value>,
    pub created_at: time::OffsetDateTime,
}

#[derive(Debug, Copy, Clone, sqlx::Type, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LogLevel {
    Debug,
    Info,
    Warn,
    Error,
}
