#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Project {
    pub id: uuid::Uuid,
    pub path: String,
    pub name: String,
    pub version: String,

    #[sqlx(json)]
    pub properties: serde_json::Map<String, serde_json::Value>,

    pub created_at: time::OffsetDateTime,
    pub updated_at: time::OffsetDateTime,
}
