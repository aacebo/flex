use crate::types;

#[derive(Clone)]
pub struct AccountStorage {
    pool: std::sync::Arc<sqlx::SqlitePool>,
}

impl AccountStorage {
    pub fn new(pool: std::sync::Arc<sqlx::SqlitePool>) -> Self {
        Self { pool }
    }

    pub async fn get_by_tenant_id(&self, tenant_id: uuid::Uuid) -> Result<Vec<types::Account>, sqlx::Error> {
        sqlx::query_as(
            r#"
            SELECT
                id,
                tenant_id,
                external_id,
                name,
                url,
                properties,
                created_at,
                updated_at
            FROM accounts
            WHERE tenant_id = $1
            ORDER BY created_at DESC
            "#,
        )
        .bind(tenant_id)
        .fetch_all(self.pool.as_ref())
        .await
    }

    pub async fn get_by_id(&self, id: uuid::Uuid) -> Result<Option<types::Account>, sqlx::Error> {
        sqlx::query_as(
            r#"
            SELECT
                id,
                tenant_id,
                external_id,
                name,
                url,
                properties,
                created_at,
                updated_at
            FROM accounts
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(self.pool.as_ref())
        .await
    }

    pub async fn get_by_external_id(
        &self,
        tenant_id: uuid::Uuid,
        external_id: &str,
    ) -> Result<Option<types::Account>, sqlx::Error> {
        sqlx::query_as(
            r#"
            SELECT
                id,
                tenant_id,
                external_id,
                name,
                url,
                properties,
                created_at,
                updated_at
            FROM accounts
            WHERE tenant_id = $1 AND external_id = $2
            "#,
        )
        .bind(tenant_id)
        .bind(external_id)
        .fetch_optional(self.pool.as_ref())
        .await
    }

    pub async fn get_by_name(&self, tenant_id: uuid::Uuid, name: &str) -> Result<Option<types::Account>, sqlx::Error> {
        sqlx::query_as(
            r#"
            SELECT
                id,
                tenant_id,
                external_id,
                name,
                url,
                properties,
                created_at,
                updated_at
            FROM accounts
            WHERE tenant_id = $1 AND name = name
            "#,
        )
        .bind(tenant_id)
        .bind(name)
        .fetch_optional(self.pool.as_ref())
        .await
    }

    pub async fn create(&self, args: AccountCreate<'_>) -> Result<types::Account, sqlx::Error> {
        sqlx::query_as(
            r#"
            INSERT INTO accounts (
                id,
                tenant_id,
                external_id,
                name,
                url,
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
                external_id,
                name,
                url,
                properties,
                created_at,
                updated_at
            "#,
        )
        .bind(uuid::Uuid::new_v4())
        .bind(args.tenant_id)
        .bind(args.external_id)
        .bind(args.name)
        .bind(args.url)
        .bind(sqlx::types::Json(args.properties.cloned().unwrap_or_default()))
        .bind(time::OffsetDateTime::now_utc())
        .bind(time::OffsetDateTime::now_utc())
        .fetch_one(self.pool.as_ref())
        .await
    }

    pub async fn update(&self, id: uuid::Uuid, args: AccountUpdate<'_>) -> Result<types::Account, sqlx::Error> {
        let record = self.get_by_id(id).await?.ok_or_else(|| sqlx::Error::RowNotFound)?;
        let mut name = record.name.as_ref();
        let mut url = record.url.as_deref();
        let mut properties = &record.properties;

        if let Some(v) = args.name {
            name = v;
        }

        if let Some(v) = args.url {
            url = Some(v);
        }

        if let Some(v) = args.properties {
            properties = v;
        }

        sqlx::query_as(
            r#"
            UPDATE accounts SET
                name = $2,
                url = $3,
                properties = $4,
                updated_at = $5
            WHERE id = $1
            RETURNING
                id,
                tenant_id,
                external_id,
                name,
                url,
                properties,
                created_at,
                updated_at
            "#,
        )
        .bind(id)
        .bind(name)
        .bind(url)
        .bind(sqlx::types::Json(properties))
        .bind(time::OffsetDateTime::now_utc())
        .fetch_one(self.pool.as_ref())
        .await
    }

    pub async fn delete(&self, id: uuid::Uuid) -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
            DELETE FROM accounts
            WHERE id = $1
            "#,
        )
        .bind(id)
        .execute(self.pool.as_ref())
        .await?;

        Ok(())
    }
}

pub struct AccountCreate<'a> {
    pub tenant_id: uuid::Uuid,
    pub external_id: &'a str,
    pub name: &'a str,
    pub url: Option<&'a str>,
    pub properties: Option<&'a serde_json::Map<String, serde_json::Value>>,
}

#[derive(Default)]
pub struct AccountUpdate<'a> {
    pub name: Option<&'a str>,
    pub url: Option<&'a str>,
    pub properties: Option<&'a serde_json::Map<String, serde_json::Value>>,
}
