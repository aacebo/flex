use std::ops::Deref;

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
        sqlx::query_as(
            r#"
            SELECT
                id,
                path,
                name,
                version,
                storage,
                properties,
                created_at,
                updated_at
            FROM projects
            ORDER BY created_at DESC
            "#,
        )
        .fetch_all(self.pool.as_ref())
        .await
    }

    pub async fn get_by_id(&self, id: uuid::Uuid) -> Result<Option<types::Project>, sqlx::Error> {
        sqlx::query_as(
            r#"
            SELECT
                id,
                path,
                name,
                version,
                storage,
                properties,
                created_at,
                updated_at
            FROM projects
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(self.pool.as_ref())
        .await
    }

    pub async fn get_by_path(&self, path: impl Into<std::path::PathBuf>) -> Result<Option<types::Project>, sqlx::Error> {
        let path = path.into();
        let path = path.display().to_string();

        sqlx::query_as(
            r#"
            SELECT
                id,
                path,
                name,
                version,
                storage,
                properties,
                created_at,
                updated_at
            FROM projects
            WHERE path = $1
            "#,
        )
        .bind(path)
        .fetch_optional(self.pool.as_ref())
        .await
    }

    pub async fn create(&self, args: ProjectCreate<'_>) -> Result<types::Project, sqlx::Error> {
        sqlx::query_as(
            r#"
            INSERT INTO projects (
                id,
                path,
                name,
                version,
                storage,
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
                path,
                name,
                version,
                storage,
                properties,
                created_at,
                updated_at
            "#,
        )
        .bind(args.id.copied().unwrap_or(uuid::Uuid::new_v4()))
        .bind(args.path.display().to_string())
        .bind(args.name)
        .bind(args.version.unwrap_or("0.0.0"))
        .bind(args.storage.display().to_string())
        .bind(sqlx::types::Json(args.properties.cloned().unwrap_or_default()))
        .bind(time::OffsetDateTime::now_utc())
        .bind(time::OffsetDateTime::now_utc())
        .fetch_one(self.pool.as_ref())
        .await
    }

    pub async fn update(&self, id: uuid::Uuid, args: ProjectUpdate<'_>) -> Result<types::Project, sqlx::Error> {
        let record = self.get_by_id(id).await?.ok_or_else(|| sqlx::Error::RowNotFound)?;
        let mut name = record.name.as_ref();
        let mut version = record.version.as_ref();
        let mut storage = record.storage.deref();
        let mut properties = &record.properties;

        if let Some(v) = args.name {
            name = v;
        }

        if let Some(v) = args.version {
            version = v;
        }

        if let Some(v) = args.storage {
            storage = v;
        }

        if let Some(v) = args.properties {
            properties = v;
        }

        sqlx::query_as(
            r#"
            UPDATE projects SET
                name = $2,
                version = $3,
                storage = $4,
                properties = $5,
                updated_at = $6
            WHERE id = $1
            RETURNING
                id,
                path,
                name,
                version,
                storage,
                properties,
                created_at,
                updated_at
            "#,
        )
        .bind(id)
        .bind(name)
        .bind(version)
        .bind(storage.display().to_string())
        .bind(sqlx::types::Json(properties))
        .bind(time::OffsetDateTime::now_utc())
        .fetch_one(self.pool.as_ref())
        .await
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

pub struct ProjectCreate<'a> {
    pub id: Option<&'a uuid::Uuid>,
    pub path: &'a std::path::PathBuf,
    pub name: &'a str,
    pub version: Option<&'a str>,
    pub storage: &'a std::path::PathBuf,
    pub properties: Option<&'a serde_json::Map<String, serde_json::Value>>,
}

#[derive(Default)]
pub struct ProjectUpdate<'a> {
    pub path: Option<&'a std::path::PathBuf>,
    pub name: Option<&'a str>,
    pub version: Option<&'a str>,
    pub storage: Option<&'a std::path::PathBuf>,
    pub properties: Option<&'a serde_json::Map<String, serde_json::Value>>,
}
