use crate::types;

#[derive(Clone)]
pub struct AccountStorage {
    pool: std::sync::Arc<sqlx::SqlitePool>,
}

impl AccountStorage {
    pub fn new(pool: std::sync::Arc<sqlx::SqlitePool>) -> Self {
        Self { pool }
    }

    pub async fn get_by_tenant_account_id(
        &self,
        tenant_id: uuid::Uuid,
        account_id: uuid::Uuid,
    ) -> Result<Option<types::Account>, sqlx::Error> {
        sqlx::query_as(
            r#"
            SELECT
                accounts.id,
                tenants_accounts.external_id,
                accounts.provider,
                accounts.name,
                accounts.url,
                tenants_accounts.properties,
                tenants_accounts.created_at,
                accounts.updated_at
            FROM tenants_accounts
            LEFT JOIN accounts
                ON accounts.id = tenants_accounts.account_id
            WHERE tenants_accounts.tenant_id = $1 AND tenants_accounts.account_id = $2
            "#,
        )
        .bind(tenant_id)
        .bind(account_id)
        .fetch_optional(self.pool.as_ref())
        .await
    }

    pub async fn get_by_tenant_id(&self, tenant_id: uuid::Uuid) -> Result<Vec<types::Account>, sqlx::Error> {
        sqlx::query_as(
            r#"
            SELECT
                accounts.id,
                tenants_accounts.external_id,
                accounts.provider,
                accounts.name,
                accounts.url,
                tenants_accounts.properties,
                tenants_accounts.created_at,
                accounts.updated_at
            FROM tenants_accounts
            LEFT JOIN accounts
                ON accounts.id = tenants_accounts.account_id
            WHERE tenants_accounts.tenant_id = $1
            ORDER BY tenants_accounts.created_at DESC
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
                external_id,
                provider,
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
        provider: types::Provider,
        external_id: &str,
    ) -> Result<Option<types::Account>, sqlx::Error> {
        sqlx::query_as(
            r#"
            SELECT
                id,
                external_id,
                provider,
                name,
                url,
                properties,
                created_at,
                updated_at
            FROM accounts
            WHERE provider = $1 AND external_id = $2
            "#,
        )
        .bind(provider)
        .bind(external_id)
        .fetch_optional(self.pool.as_ref())
        .await
    }

    pub async fn get_by_tenant_external_id(
        &self,
        tenant_id: uuid::Uuid,
        external_id: &str,
    ) -> Result<Option<types::Account>, sqlx::Error> {
        sqlx::query_as(
            r#"
            SELECT
                accounts.id,
                tenants_accounts.external_id,
                accounts.provider,
                accounts.name,
                accounts.url,
                tenants_accounts.properties,
                tenants_accounts.created_at,
                accounts.updated_at
            FROM tenants_accounts
            LEFT JOIN accounts
                ON accounts.id = tenants_accounts.account_id
            WHERE tenants_accounts.tenant_id = $1 AND tenants_accounts.external_id = $2
            ORDER BY tenants_accounts.created_at DESC
            "#,
        )
        .bind(tenant_id)
        .bind(external_id)
        .fetch_optional(self.pool.as_ref())
        .await
    }

    pub async fn create(&self, args: AccountCreate<'_>) -> Result<types::Account, sqlx::Error> {
        sqlx::query_as(
            r#"
            INSERT INTO accounts (
                id,
                external_id,
                provider,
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
                external_id,
                provider,
                name,
                url,
                properties,
                created_at,
                updated_at
            "#,
        )
        .bind(uuid::Uuid::new_v4())
        .bind(args.external_id)
        .bind(args.provider)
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
                external_id,
                provider,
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

    pub async fn link_tenant(&self, args: TenantAccountLink<'_>) -> Result<types::TenantAccount, sqlx::Error> {
        sqlx::query_as(
            r#"
            INSERT INTO tenants_accounts (
                tenant_id,
                account_id,
                external_id,
                properties,
                created_at
            ) VALUES (
                $1,
                $2,
                $3,
                $4,
                $5
            ) ON CONFLICT (tenant_id, account_id) DO UPDATE SET
                external_id = $3,
                properties = $5
            RETURNING
                tenant_id,
                account_id,
                external_id,
                properties,
                created_at
            "#,
        )
        .bind(args.tenant_id)
        .bind(args.account_id)
        .bind(args.external_id)
        .bind(sqlx::types::Json(args.properties.cloned().unwrap_or_default()))
        .bind(time::OffsetDateTime::now_utc())
        .fetch_one(self.pool.as_ref())
        .await
    }
}

pub struct AccountCreate<'a> {
    pub external_id: &'a str,
    pub provider: &'a types::Provider,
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

#[derive(Default)]
pub struct TenantAccountLink<'a> {
    pub tenant_id: uuid::Uuid,
    pub account_id: uuid::Uuid,
    pub external_id: Option<&'a str>,
    pub properties: Option<&'a serde_json::Map<String, serde_json::Value>>,
}
