#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Token {
    pub id: uuid::Uuid,
    pub tenant_id: uuid::Uuid,
    pub account_id: uuid::Uuid,
    pub client_id: String,
    pub audience: String,
    #[sqlx(json)]
    pub scopes: sqlx::types::Json<Vec<String>>,
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub expires_at: Option<time::OffsetDateTime>,
    pub created_at: time::OffsetDateTime,
    pub updated_at: time::OffsetDateTime,
}
