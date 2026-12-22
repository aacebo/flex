use crate::types;

#[derive(Clone)]
pub struct ProjectStorage {
    pool: std::sync::Arc<sqlx::SqlitePool>,
}

impl ProjectStorage {
    pub fn new(pool: std::sync::Arc<sqlx::SqlitePool>) -> Self {
        Self { pool }
    }

    pub async fn get(&self) -> Result<Vec<types::Project>, sqlx::Error> {
        let records = sqlx::query_as(
            r#"
            SELECT
                id,
                path,
                name,
                version,
                properties,
                created_at,
                updated_at
            FROM projects
            ORDER BY created_at DESC
            "#,
        )
        .fetch_all(self.pool.as_ref())
        .await?;

        Ok(records)
    }

    pub async fn get_by_id(&self, id: uuid::Uuid) -> Result<Option<types::Project>, sqlx::Error> {
        let record = sqlx::query_as(
            r#"
            SELECT
                id,
                path,
                name,
                version,
                properties,
                created_at,
                updated_at
            FROM projects
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(self.pool.as_ref())
        .await?;

        Ok(record)
    }

    pub async fn get_by_path(&self, path: impl Into<std::path::PathBuf>) -> Result<Option<types::Project>, sqlx::Error> {
        let path = path.into();
        let path = path.display().to_string();
        let record = sqlx::query_as(
            r#"
            SELECT
                id,
                path,
                name,
                version,
                properties,
                created_at,
                updated_at
            FROM projects
            WHERE path = $1
            "#,
        )
        .bind(path)
        .fetch_optional(self.pool.as_ref())
        .await?;

        Ok(record)
    }

    pub async fn create(&self, record: types::Project) -> Result<types::Project, sqlx::Error> {
        let record = sqlx::query_as(
            r#"
            INSERT INTO projects (
                id,
                path,
                name,
                version,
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
                $7
            ) RETURNING
                id,
                path,
                name,
                version,
                properties,
                created_at,
                updated_at
            "#,
        )
        .bind(record.id)
        .bind(&record.path)
        .bind(&record.name)
        .bind(&record.version)
        .bind(serde_json::Value::Object(record.properties))
        .bind(record.created_at)
        .bind(record.updated_at)
        .fetch_one(self.pool.as_ref())
        .await?;

        Ok(record)
    }

    pub async fn update(&self, record: types::Project) -> Result<types::Project, sqlx::Error> {
        let record = sqlx::query_as(
            r#"
            UPDATE projects SET
                name = $2,
                version = $3,
                properties = $4,
                updated_at = $5
            WHERE id = $1
            RETURNING
                id,
                path,
                name,
                version,
                properties,
                created_at,
                updated_at
            "#,
        )
        .bind(record.id)
        .bind(&record.name)
        .bind(&record.version)
        .bind(serde_json::Value::Object(record.properties))
        .bind(record.updated_at)
        .fetch_one(self.pool.as_ref())
        .await?;

        Ok(record)
    }

    pub async fn delete(&self, id: uuid::Uuid) -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
            DELETE FROM projects
            WHERE id = $1
            "#,
        )
        .bind(id)
        .execute(self.pool.as_ref())
        .await?;

        Ok(())
    }
}
