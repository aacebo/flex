#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Account {
    pub id: String,
    pub tenant_id: String,
    pub scopes: Vec<String>,
    pub access_token: String,
    pub expires_at: Option<time::OffsetDateTime>,

    #[serde(flatten)]
    pub properties: serde_json::Map<String, serde_json::Value>,
}
