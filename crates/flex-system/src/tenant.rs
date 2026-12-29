use crate::types;

#[derive(Clone)]
pub struct TenantStorage {
    pool: std::sync::Arc<sqlx::SqlitePool>,
}

impl TenantStorage {
    pub fn new(pool: std::sync::Arc<sqlx::SqlitePool>) -> Self {
        Self { pool }
    }

    pub async fn get(&self) -> Result<Vec<types::Tenant>, sqlx::Error> {
        sqlx::query_as(
            r#"
            SELECT
                id,
                external_id,
                provider,
                name,
                domain,
                properties,
                created_at,
                updated_at
            FROM tenants
            ORDER BY created_at DESC
            "#,
        )
        .fetch_all(self.pool.as_ref())
        .await
    }

    pub async fn get_by_id(&self, id: uuid::Uuid) -> Result<Option<types::Tenant>, sqlx::Error> {
        sqlx::query_as(
            r#"
            SELECT
                id,
                external_id,
                provider,
                name,
                domain,
                properties,
                created_at,
                updated_at
            FROM tenants
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(self.pool.as_ref())
        .await
    }

    pub async fn get_by_external_id(
        &self,
        provider: types::Provider,
        external_id: &str,
    ) -> Result<Option<types::Tenant>, sqlx::Error> {
        sqlx::query_as(
            r#"
            SELECT
                id,
                external_id,
                provider,
                name,
                domain,
                properties,
                created_at,
                updated_at
            FROM tenants
            WHERE provider = $1 AND external_id = $2
            "#,
        )
        .bind(provider)
        .bind(external_id)
        .fetch_optional(self.pool.as_ref())
        .await
    }

    pub async fn get_by_name(&self, name: &str) -> Result<Option<types::Tenant>, sqlx::Error> {
        sqlx::query_as(
            r#"
            SELECT
                id,
                external_id,
                provider,
                name,
                domain,
                properties,
                created_at,
                updated_at
            FROM tenants
            WHERE name = $1
            "#,
        )
        .bind(name)
        .fetch_optional(self.pool.as_ref())
        .await
    }

    pub async fn create(&self, args: TenantCreate<'_>) -> Result<types::Tenant, sqlx::Error> {
        sqlx::query_as(
            r#"
            INSERT INTO tenants (
                id,
                external_id,
                provider,
                name,
                domain,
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
                external_id,
                provider,
                name,
                domain,
                properties,
                created_at,
                updated_at
            "#,
        )
        .bind(uuid::Uuid::new_v4())
        .bind(args.external_id)
        .bind(args.provider)
        .bind(args.name)
        .bind(args.domain)
        .bind(sqlx::types::Json(args.properties.cloned().unwrap_or_default()))
        .bind(time::OffsetDateTime::now_utc())
        .bind(time::OffsetDateTime::now_utc())
        .fetch_one(self.pool.as_ref())
        .await
    }

    pub async fn update(&self, id: uuid::Uuid, args: TenantUpdate<'_>) -> Result<types::Tenant, sqlx::Error> {
        let record = self.get_by_id(id).await?.ok_or_else(|| sqlx::Error::RowNotFound)?;
        let mut name = record.name.as_ref();
        let mut domain = record.domain.as_deref();
        let mut properties = &record.properties;

        if let Some(v) = args.name {
            name = v;
        }

        if let Some(v) = args.domain {
            domain = Some(v);
        }

        if let Some(v) = args.properties {
            properties = v;
        }

        sqlx::query_as(
            r#"
            UPDATE tenants SET
                name = $2,
                domain = $3,
                properties = $4,
                updated_at = $5
            WHERE id = $1
            RETURNING
                id,
                external_id,
                provider,
                name,
                domain,
                properties,
                created_at,
                updated_at
            "#,
        )
        .bind(id)
        .bind(name)
        .bind(domain)
        .bind(sqlx::types::Json(properties))
        .bind(time::OffsetDateTime::now_utc())
        .fetch_one(self.pool.as_ref())
        .await
    }

    pub async fn delete(&self, id: uuid::Uuid) -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
            DELETE FROM tenants
            WHERE id = $1
            "#,
        )
        .bind(id)
        .execute(self.pool.as_ref())
        .await?;

        Ok(())
    }
}

pub struct TenantCreate<'a> {
    pub external_id: &'a str,
    pub provider: &'a types::Provider,
    pub name: &'a str,
    pub domain: Option<&'a str>,
    pub properties: Option<&'a serde_json::Map<String, serde_json::Value>>,
}

#[derive(Default)]
pub struct TenantUpdate<'a> {
    pub name: Option<&'a str>,
    pub domain: Option<&'a str>,
    pub properties: Option<&'a serde_json::Map<String, serde_json::Value>>,
}
