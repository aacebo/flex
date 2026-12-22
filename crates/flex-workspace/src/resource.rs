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
        let records = sqlx::query_as(
            r#"
            SELECT
                id,
                account_id,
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
        .await?;

        Ok(records)
    }

    pub async fn get_by_account_id(&self, account_id: uuid::Uuid) -> Result<Vec<types::Resource>, sqlx::Error> {
        let records = sqlx::query_as(
            r#"
            SELECT
                id,
                account_id,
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
        .await?;

        Ok(records)
    }

    pub async fn get_by_id(&self, id: uuid::Uuid) -> Result<Option<types::Resource>, sqlx::Error> {
        let record = sqlx::query_as(
            r#"
            SELECT
                id,
                account_id,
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

    pub async fn get_by_name(&self, account_id: uuid::Uuid, name: &str) -> Result<Option<types::Resource>, sqlx::Error> {
        let record = sqlx::query_as(
            r#"
            SELECT
                id,
                account_id,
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
        .await?;

        Ok(record)
    }

    pub async fn create(&self, record: types::Resource) -> Result<types::Resource, sqlx::Error> {
        let record = sqlx::query_as(
            r#"
            INSERT INTO resources (
                id,
                account_id,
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
                $7
            ) RETURNING
                id,
                account_id,
                name,
                type,
                properties,
                created_at,
                updated_at
            "#,
        )
        .bind(record.id)
        .bind(record.account_id)
        .bind(&record.name)
        .bind(&record.kind)
        .bind(serde_json::Value::Object(record.properties))
        .bind(record.created_at)
        .bind(record.updated_at)
        .fetch_one(self.pool.as_ref())
        .await?;

        Ok(record)
    }

    pub async fn update(&self, record: types::Resource) -> Result<types::Resource, sqlx::Error> {
        let record = sqlx::query_as(
            r#"
            UPDATE resources SET
                name = $2,
                properties = $3,
                updated_at = $4
            WHERE id = $1
            RETURNING
                id,
                account_id,
                name,
                type,
                properties,
                created_at,
                updated_at
            "#,
        )
        .bind(record.id)
        .bind(&record.name)
        .bind(serde_json::Value::Object(record.properties))
        .bind(record.updated_at)
        .fetch_one(self.pool.as_ref())
        .await?;

        Ok(record)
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
