use crate::types::Provider;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Tenant {
    pub id: uuid::Uuid,
    pub external_id: String,
    pub provider: Provider,
    pub name: String,
    pub domain: Option<String>,

    #[sqlx(json)]
    pub properties: serde_json::Map<String, serde_json::Value>,
    pub created_at: time::OffsetDateTime,
    pub updated_at: time::OffsetDateTime,
}
