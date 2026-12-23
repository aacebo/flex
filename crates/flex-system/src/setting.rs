use crate::types;

#[derive(Clone)]
pub struct SettingStorage {
    pool: std::sync::Arc<sqlx::SqlitePool>,
}

impl SettingStorage {
    pub fn new(pool: std::sync::Arc<sqlx::SqlitePool>) -> Self {
        Self { pool }
    }

    pub async fn get(&self) -> Result<Vec<types::Setting>, sqlx::Error> {
        sqlx::query_as(
            r#"
            SELECT
                key,
                value,
                created_at,
                updated_at
            FROM settings
            ORDER BY created_at DESC
            "#,
        )
        .fetch_all(self.pool.as_ref())
        .await
    }

    pub async fn get_by_key(&self, key: &str) -> Result<Option<types::Setting>, sqlx::Error> {
        sqlx::query_as(
            r#"
            SELECT
                key,
                value,
                created_at,
                updated_at
            FROM settings
            WHERE key = $1
            "#,
        )
        .bind(key)
        .fetch_optional(self.pool.as_ref())
        .await
    }

    pub async fn get_value_by_key<T>(&self, key: &str) -> Result<Option<T>, Box<dyn std::error::Error>>
    where
        T: serde::de::DeserializeOwned,
    {
        let result: Option<types::Setting> = sqlx::query_as(
            r#"
            SELECT
                key,
                value,
                created_at,
                updated_at
            FROM settings
            WHERE key = $1
            "#,
        )
        .bind(key)
        .fetch_optional(self.pool.as_ref())
        .await?;

        match result {
            None => Ok(None),
            Some(setting) => Ok(serde_json::from_value(setting.value)?),
        }
    }

    pub async fn create(&self, key: &str, value: serde_json::Value) -> Result<types::Setting, sqlx::Error> {
        sqlx::query_as(
            r#"
            INSERT INTO settings (
                key,
                value,
                created_at,
                updated_at
            ) VALUES (
                $1,
                $2,
                $3,
                $4
            ) RETURNING
                key,
                value,
                created_at,
                updated_at
            "#,
        )
        .bind(key)
        .bind(value)
        .bind(time::OffsetDateTime::now_utc())
        .bind(time::OffsetDateTime::now_utc())
        .fetch_one(self.pool.as_ref())
        .await
    }

    pub async fn update(&self, key: &str, value: serde_json::Value) -> Result<types::Setting, sqlx::Error> {
        sqlx::query_as(
            r#"
            UPDATE settings SET
                value = $2,
                updated_at = $3
            WHERE key = $1
            RETURNING
                key,
                value,
                created_at,
                updated_at
            "#,
        )
        .bind(key)
        .bind(value)
        .bind(time::OffsetDateTime::now_utc())
        .fetch_one(self.pool.as_ref())
        .await
    }

    pub async fn upsert(&self, key: &str, value: serde_json::Value) -> Result<types::Setting, sqlx::Error> {
        sqlx::query_as(
            r#"
            INSERT INTO settings (
                key,
                value,
                created_at,
                updated_at
            ) VALUES (
                $1,
                $2,
                $3,
                $4
            ) ON CONFLICT (key) DO UPDATE SET
                value = $2,
                updated_at = $4
            RETURNING
                key,
                value,
                created_at,
                updated_at
            "#,
        )
        .bind(key)
        .bind(value)
        .bind(time::OffsetDateTime::now_utc())
        .bind(time::OffsetDateTime::now_utc())
        .fetch_one(self.pool.as_ref())
        .await
    }

    pub async fn delete(&self, key: &str) -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
            DELETE FROM settings
            WHERE id = $1
            "#,
        )
        .bind(key)
        .execute(self.pool.as_ref())
        .await?;

        Ok(())
    }
}
