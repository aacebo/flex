use crate::types;

#[derive(Clone)]
pub struct TokenStorage {
    pool: std::sync::Arc<sqlx::SqlitePool>,
}

impl TokenStorage {
    pub fn new(pool: std::sync::Arc<sqlx::SqlitePool>) -> Self {
        Self { pool }
    }

    pub async fn get_by_account_id(&self, account_id: uuid::Uuid) -> Result<Vec<types::Token>, sqlx::Error> {
        sqlx::query_as(
            r#"
            SELECT
                id,
                tenant_id,
                account_id,
                client_id,
                audience,
                scopes,
                access_token,
                refresh_token,
                expires_at,
                created_at,
                updated_at
            FROM tokens
            WHERE account_id = $1
            AND (expires_at IS NULL OR expires_at > datetime('now', '+5 minutes'))
            ORDER BY created_at DESC
            "#,
        )
        .bind(account_id)
        .fetch_all(self.pool.as_ref())
        .await
    }

    pub async fn get_by_tenant_id(&self, tenant_id: uuid::Uuid) -> Result<Vec<types::Token>, sqlx::Error> {
        sqlx::query_as(
            r#"
            SELECT
                id,
                tenant_id,
                account_id,
                client_id,
                audience,
                scopes,
                access_token,
                refresh_token,
                expires_at,
                created_at,
                updated_at
            FROM tokens
            WHERE tenant_id = $1
            AND (expires_at IS NULL OR expires_at > datetime('now', '+5 minutes'))
            ORDER BY created_at DESC
            "#,
        )
        .bind(tenant_id)
        .fetch_all(self.pool.as_ref())
        .await
    }

    pub async fn get_by_tenant_account_id(
        &self,
        tenant_id: uuid::Uuid,
        account_id: uuid::Uuid,
    ) -> Result<Vec<types::Token>, sqlx::Error> {
        sqlx::query_as(
            r#"
            SELECT
                id,
                tenant_id,
                account_id,
                client_id,
                audience,
                scopes,
                access_token,
                refresh_token,
                expires_at,
                created_at,
                updated_at
            FROM tokens
            WHERE tenant_id = $1
            AND account_id = $2
            AND (expires_at IS NULL OR expires_at > datetime('now', '+5 minutes'))
            "#,
        )
        .bind(tenant_id)
        .bind(account_id)
        .fetch_all(self.pool.as_ref())
        .await
    }

    pub async fn get_by_id(&self, id: uuid::Uuid) -> Result<Option<types::Token>, sqlx::Error> {
        sqlx::query_as(
            r#"
            SELECT
                id,
                tenant_id,
                account_id,
                client_id,
                audience,
                scopes,
                access_token,
                refresh_token,
                expires_at,
                created_at,
                updated_at
            FROM tokens
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(self.pool.as_ref())
        .await
    }

    pub async fn create(&self, args: TokenCreate<'_>) -> Result<types::Token, sqlx::Error> {
        sqlx::query_as(
            r#"
            INSERT INTO tokens (
                id,
                tenant_id,
                account_id,
                client_id,
                audience,
                scopes,
                access_token,
                refresh_token,
                expires_at,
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
                tenant_id,
                account_id,
                client_id,
                audience,
                scopes,
                access_token,
                refresh_token,
                expires_at,
                created_at,
                updated_at
            "#,
        )
        .bind(uuid::Uuid::new_v4())
        .bind(args.tenant_id)
        .bind(args.account_id)
        .bind(args.client_id)
        .bind(args.audience)
        .bind(sqlx::types::Json(args.scopes))
        .bind(args.access_token)
        .bind(args.refresh_token)
        .bind(args.expires_at)
        .bind(time::OffsetDateTime::now_utc())
        .bind(time::OffsetDateTime::now_utc())
        .fetch_one(self.pool.as_ref())
        .await
    }

    pub async fn update(&self, id: uuid::Uuid, args: TokenUpdate<'_>) -> Result<types::Token, sqlx::Error> {
        let record = self.get_by_id(id).await?.ok_or_else(|| sqlx::Error::RowNotFound)?;
        let mut scopes = record.scopes.as_slice();
        let mut access_token = record.access_token.as_ref();
        let mut refresh_token = record.refresh_token.as_deref();
        let mut expires_at = record.expires_at;

        if let Some(v) = args.scopes {
            scopes = v;
        }

        if let Some(v) = args.access_token {
            access_token = v;
        }

        if let Some(v) = args.refresh_token {
            refresh_token = Some(v);
        }

        if let Some(v) = args.expires_at {
            expires_at = Some(v);
        }

        sqlx::query_as(
            r#"
            UPDATE tokens SET
                scopes = $2,
                access_token = $3,
                refresh_token = $4,
                expires_at = $5,
                updated_at = $6
            WHERE id = $1
            RETURNING
                id,
                tenant_id,
                account_id,
                client_id,
                audience,
                scopes,
                access_token,
                refresh_token,
                expires_at,
                created_at,
                updated_at
            "#,
        )
        .bind(id)
        .bind(sqlx::types::Json(scopes))
        .bind(access_token)
        .bind(refresh_token)
        .bind(expires_at)
        .bind(time::OffsetDateTime::now_utc())
        .fetch_one(self.pool.as_ref())
        .await
    }

    pub async fn delete(&self, id: uuid::Uuid) -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
            DELETE FROM tokens
            WHERE id = $1
            "#,
        )
        .bind(id)
        .execute(self.pool.as_ref())
        .await?;

        Ok(())
    }
}

pub struct TokenCreate<'a> {
    pub tenant_id: uuid::Uuid,
    pub account_id: uuid::Uuid,
    pub client_id: &'a str,
    pub audience: &'a str,
    pub scopes: &'a [String],
    pub access_token: &'a str,
    pub refresh_token: Option<&'a str>,
    pub expires_at: Option<time::OffsetDateTime>,
}

#[derive(Default)]
pub struct TokenUpdate<'a> {
    pub scopes: Option<&'a [String]>,
    pub access_token: Option<&'a str>,
    pub refresh_token: Option<&'a str>,
    pub expires_at: Option<time::OffsetDateTime>,
}
