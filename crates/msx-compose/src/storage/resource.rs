use crate::ComposeError;

#[derive(Clone)]
pub struct ResourceStorage {
    pool: std::sync::Arc<sqlx::SqlitePool>,
}

impl ResourceStorage {
    pub fn new(pool: std::sync::Arc<sqlx::SqlitePool>) -> Self {
        Self { pool }
    }

    pub async fn get_by_project_id(&self, project_id: uuid::Uuid) -> Result<Vec<ResourceRecord>, ComposeError> {
        let records = sqlx::query_as(
            r#"
            SELECT
                id,
                tenant_id,
                project_id,
                source,
                name,
                type,
                properties,
                created_at,
                updated_at
            FROM resources
            WHERE project_id = $1
            ORDER BY created_at DESC
            "#,
        )
        .bind(project_id)
        .fetch_all(self.pool.as_ref())
        .await?;

        Ok(records)
    }

    pub async fn get_by_tenant_id(&self, tenant_id: uuid::Uuid) -> Result<Vec<ResourceRecord>, ComposeError> {
        let records = sqlx::query_as(
            r#"
            SELECT
                id,
                tenant_id,
                project_id,
                source,
                name,
                type,
                properties,
                created_at,
                updated_at
            FROM resources
            WHERE tenant_id = $1
            ORDER BY created_at DESC
            "#,
        )
        .bind(tenant_id)
        .fetch_all(self.pool.as_ref())
        .await?;

        Ok(records)
    }

    pub async fn get_by_id(&self, id: uuid::Uuid) -> Result<Option<ResourceRecord>, ComposeError> {
        let record = sqlx::query_as(
            r#"
            SELECT
                id,
                tenant_id,
                project_id,
                source,
                name,
                type,
                properties,
                created_at,
                updated_at
            FROM resources
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(self.pool.as_ref())
        .await?;

        Ok(record)
    }

    pub async fn get_by_name(&self, project_id: uuid::Uuid, name: &str) -> Result<Option<ResourceRecord>, ComposeError> {
        let record = sqlx::query_as(
            r#"
            SELECT
                id,
                tenant_id,
                project_id,
                source,
                name,
                type,
                properties,
                created_at,
                updated_at
            FROM resources
            WHERE project_id = $1 AND name = $2
            "#,
        )
        .bind(project_id)
        .bind(name)
        .fetch_optional(self.pool.as_ref())
        .await?;

        Ok(record)
    }

    pub async fn create(&self, record: ResourceRecord) -> Result<ResourceRecord, ComposeError> {
        let record = sqlx::query_as(
            r#"
            INSERT INTO resources (
                id,
                tenant_id,
                project_id,
                source,
                name,
                type,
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
                tenant_id,
                project_id,
                source,
                name,
                type,
                properties,
                created_at,
                updated_at
            "#,
        )
        .bind(record.id)
        .bind(record.tenant_id)
        .bind(record.project_id)
        .bind(&record.source)
        .bind(&record.name)
        .bind(&record.kind)
        .bind(serde_json::to_string(&record.properties)?)
        .bind(record.created_at)
        .bind(record.updated_at)
        .fetch_one(self.pool.as_ref())
        .await?;

        Ok(record)
    }

    pub async fn update(&self, record: ResourceRecord) -> Result<ResourceRecord, ComposeError> {
        let record = sqlx::query_as(
            r#"
            UPDATE resources SET
                name = $2,
                properties = $3,
                updated_at = $4
            WHERE id = $1
            RETURNING
                id,
                tenant_id,
                project_id,
                source,
                name,
                type,
                properties,
                created_at,
                updated_at
            "#,
        )
        .bind(record.id)
        .bind(&record.name)
        .bind(serde_json::to_string(&record.properties)?)
        .bind(record.updated_at)
        .fetch_one(self.pool.as_ref())
        .await?;

        Ok(record)
    }

    pub async fn delete(&self, id: uuid::Uuid) -> Result<(), ComposeError> {
        sqlx::query(
            r#"
            DELETE FROM resources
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
pub struct ResourceRecord {
    pub id: uuid::Uuid,
    pub tenant_id: uuid::Uuid,
    pub project_id: uuid::Uuid,
    pub source: String,
    pub name: String,
    #[sqlx(rename = "type")]
    pub kind: String,
    #[sqlx(json)]
    pub properties: serde_json::Map<String, serde_json::Value>,
    pub created_at: time::OffsetDateTime,
    pub updated_at: time::OffsetDateTime,
}
