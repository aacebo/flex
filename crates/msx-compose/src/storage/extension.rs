use crate::ComposeError;

#[derive(Clone)]
pub struct ExtensionStorage {
    pool: std::sync::Arc<sqlx::SqlitePool>,
}

impl ExtensionStorage {
    pub fn new(pool: std::sync::Arc<sqlx::SqlitePool>) -> Self {
        Self { pool }
    }

    pub async fn get_by_project_id(&self, project_id: uuid::Uuid) -> Result<Vec<ExtensionRecord>, ComposeError> {
        let records = sqlx::query_as(
            r#"
            SELECT
                project_id,
                name,
                properties,
                created_at,
                updated_at
            FROM extensions
            WHERE project_id = $1
            ORDER BY created_at DESC
            "#,
        )
        .bind(project_id)
        .fetch_all(self.pool.as_ref())
        .await?;

        Ok(records)
    }

    pub async fn create(&self, record: ExtensionRecord) -> Result<ExtensionRecord, ComposeError> {
        let record = sqlx::query_as(
            r#"
            INSERT INTO extensions (
                project_id,
                name,
                properties,
                created_at,
                updated_at
            ) VALUES (
                $1,
                $2,
                $3,
                $4,
                $5
            ) RETURNING
                project_id,
                name,
                properties,
                created_at,
                updated_at
            "#,
        )
        .bind(record.project_id)
        .bind(&record.name)
        .bind(serde_json::to_string(&record.properties)?)
        .bind(record.created_at)
        .bind(record.updated_at)
        .fetch_one(self.pool.as_ref())
        .await?;

        Ok(record)
    }

    pub async fn update(&self, record: ExtensionRecord) -> Result<ExtensionRecord, ComposeError> {
        let record = sqlx::query_as(
            r#"
            UPDATE extensions SET
                properties = $3,
                updated_at = $4
            WHERE project_id = $1 AND name = $2
            RETURNING
                project_id,
                name,
                properties,
                created_at,
                updated_at
            "#,
        )
        .bind(record.project_id)
        .bind(&record.name)
        .bind(serde_json::to_string(&record.properties)?)
        .bind(record.updated_at)
        .fetch_one(self.pool.as_ref())
        .await?;

        Ok(record)
    }

    pub async fn delete(&self, project_id: uuid::Uuid, name: &str) -> Result<(), ComposeError> {
        sqlx::query(
            r#"
            DELETE FROM extensions
            WHERE project_id = $1 AND name = $2
            "#,
        )
        .bind(project_id)
        .bind(name)
        .execute(self.pool.as_ref())
        .await?;

        Ok(())
    }
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ExtensionRecord {
    pub project_id: uuid::Uuid,
    pub name: String,
    #[sqlx(json)]
    pub properties: serde_json::Map<String, serde_json::Value>,
    pub created_at: time::OffsetDateTime,
    pub updated_at: time::OffsetDateTime,
}
