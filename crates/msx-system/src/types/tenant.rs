#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Tenant {
    pub id: uuid::Uuid,

    #[sqlx(rename = "type")]
    pub kind: String,

    pub name: String,
    pub domain: Option<String>,

    #[sqlx(json)]
    pub properties: serde_json::Map<String, serde_json::Value>,

    pub created_at: time::OffsetDateTime,
    pub updated_at: time::OffsetDateTime,
}
