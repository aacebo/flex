#[derive(Debug, Clone, sqlx::FromRow, serde::Serialize, serde::Deserialize)]
pub struct Resource {
    pub id: uuid::Uuid,
    pub account_id: uuid::Uuid,
    pub external_id: String,
    pub name: String,

    #[serde(rename = "type")]
    #[sqlx(rename = "type")]
    pub kind: String,

    #[serde(flatten)]
    #[sqlx(json)]
    pub properties: serde_json::Map<String, serde_json::Value>,
    pub created_at: time::OffsetDateTime,
    pub updated_at: time::OffsetDateTime,
}
