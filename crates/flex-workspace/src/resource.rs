use crate::types;

#[derive(Clone)]
pub struct ResourceStorage {
    pool: std::sync::Arc<sqlx::SqlitePool>,
}

impl ResourceStorage {
    pub fn new(pool: std::sync::Arc<sqlx::SqlitePool>) -> Self {
        Self { pool }
    }

    pub async fn get(&self) -> Result<Vec<types::Resource>, sqlx::Error> {
        sqlx::query_as(
            r#"
            SELECT
                id,
                account_id,
                external_id,
                name,
                type,
                properties,
                created_at,
                updated_at
            FROM resources
            ORDER BY created_at DESC
            "#,
        )
        .fetch_all(self.pool.as_ref())
        .await
    }

    pub async fn get_by_account_id(&self, account_id: uuid::Uuid) -> Result<Vec<types::Resource>, sqlx::Error> {
        sqlx::query_as(
            r#"
            SELECT
                id,
                account_id,
                external_id,
                name,
                type,
                properties,
                created_at,
                updated_at
            FROM resources
            WHERE account_id = $1
            ORDER BY created_at DESC
            "#,
        )
        .bind(account_id)
        .fetch_all(self.pool.as_ref())
        .await
    }

    pub async fn get_by_id(&self, id: uuid::Uuid) -> Result<Option<types::Resource>, sqlx::Error> {
        sqlx::query_as(
            r#"
            SELECT
                id,
                account_id,
                external_id,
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
        .await
    }

    pub async fn get_by_name(&self, account_id: uuid::Uuid, name: &str) -> Result<Option<types::Resource>, sqlx::Error> {
        sqlx::query_as(
            r#"
            SELECT
                id,
                account_id,
                external_id,
                name,
                type,
                properties,
                created_at,
                updated_at
            FROM resources
            WHERE account_id = $1 AND name = $2
            "#,
        )
        .bind(account_id)
        .bind(name)
        .fetch_optional(self.pool.as_ref())
        .await
    }

    pub async fn create(&self, args: ResourceCreate<'_>) -> Result<types::Resource, sqlx::Error> {
        sqlx::query_as(
            r#"
            INSERT INTO resources (
                id,
                account_id,
                external_id,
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
                account_id,
                external_id,
                name,
                type,
                properties,
                created_at,
                updated_at
            "#,
        )
        .bind(uuid::Uuid::new_v4())
        .bind(args.account_id)
        .bind(args.external_id)
        .bind(args.name)
        .bind(args.kind)
        .bind(sqlx::types::Json(args.properties.cloned().unwrap_or_default()))
        .bind(time::OffsetDateTime::now_utc())
        .bind(time::OffsetDateTime::now_utc())
        .fetch_one(self.pool.as_ref())
        .await
    }

    pub async fn update(&self, id: uuid::Uuid, args: ResourceUpdate<'_>) -> Result<types::Resource, sqlx::Error> {
        let record = self.get_by_id(id).await?.ok_or_else(|| sqlx::Error::RowNotFound)?;
        let mut name = record.name.as_ref();
        let mut properties = &record.properties;

        if let Some(v) = args.name {
            name = v;
        }

        if let Some(v) = args.properties {
            properties = v;
        }

        sqlx::query_as(
            r#"
            UPDATE resources SET
                name = $2,
                properties = $3,
                updated_at = $4
            WHERE id = $1
            RETURNING
                id,
                account_id,
                external_id,
                name,
                type,
                properties,
                created_at,
                updated_at
            "#,
        )
        .bind(id)
        .bind(name)
        .bind(sqlx::types::Json(properties))
        .bind(time::OffsetDateTime::now_utc())
        .fetch_one(self.pool.as_ref())
        .await
    }

    pub async fn delete(&self, id: uuid::Uuid) -> Result<(), sqlx::Error> {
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

pub struct ResourceCreate<'a> {
    pub account_id: uuid::Uuid,
    pub external_id: &'a str,
    pub name: &'a str,
    pub kind: &'a str,
    pub properties: Option<&'a serde_json::Map<String, serde_json::Value>>,
}

#[derive(Default)]
pub struct ResourceUpdate<'a> {
    pub name: Option<&'a str>,
    pub properties: Option<&'a serde_json::Map<String, serde_json::Value>>,
}
