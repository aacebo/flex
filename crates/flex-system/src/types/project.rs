#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Project {
    pub id: uuid::Uuid,

    #[sqlx(try_from = "String")]
    pub path: std::path::PathBuf,
    pub name: String,
    pub version: String,

    #[sqlx(try_from = "String")]
    pub storage: std::path::PathBuf,

    #[sqlx(json)]
    pub properties: serde_json::Map<String, serde_json::Value>,
    pub created_at: time::OffsetDateTime,
    pub updated_at: time::OffsetDateTime,
}
