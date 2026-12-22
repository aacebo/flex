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
        let records = sqlx::query_as(
            r#"
            SELECT
                id,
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
            ORDER BY created_at DESC
            "#,
        )
        .bind(account_id)
        .fetch_all(self.pool.as_ref())
        .await?;

        Ok(records)
    }

    pub async fn get_by_id(&self, id: uuid::Uuid) -> Result<Option<types::Token>, sqlx::Error> {
        let record = sqlx::query_as(
            r#"
            SELECT
                id,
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
        .await?;

        Ok(record)
    }

    pub async fn create(&self, record: types::Token) -> Result<types::Token, sqlx::Error> {
        let record = sqlx::query_as(
            r#"
            INSERT INTO tokens (
                id,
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
                $10
            ) RETURNING
                id,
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
        .bind(record.id)
        .bind(record.account_id)
        .bind(&record.client_id)
        .bind(&record.audience)
        .bind(serde_json::Value::Array(record.scopes))
        .bind(&record.access_token)
        .bind(&record.refresh_token)
        .bind(record.expires_at)
        .bind(record.created_at)
        .bind(record.updated_at)
        .fetch_one(self.pool.as_ref())
        .await?;

        Ok(record)
    }

    pub async fn update(&self, record: types::Token) -> Result<types::Token, sqlx::Error> {
        let record = sqlx::query_as(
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
        .bind(record.id)
        .bind(serde_json::Value::Array(record.scopes))
        .bind(&record.access_token)
        .bind(&record.refresh_token)
        .bind(record.expires_at)
        .bind(record.updated_at)
        .fetch_one(self.pool.as_ref())
        .await?;

        Ok(record)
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
