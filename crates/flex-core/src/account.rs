use crate::Context;

#[async_trait::async_trait]
pub trait AccountContext {
    async fn account(&self) -> Option<std::sync::Arc<Account>>;
    async fn try_account(&self) -> Result<std::sync::Arc<Account>, Box<dyn std::error::Error>>;
    fn with_account(&self, account: Account) -> Context;
}

#[async_trait::async_trait]
impl AccountContext for Context {
    async fn account(&self) -> Option<std::sync::Arc<Account>> {
        self.get().await
    }

    async fn try_account(&self) -> Result<std::sync::Arc<Account>, Box<dyn std::error::Error>> {
        self.try_get().await
    }

    fn with_account(&self, account: Account) -> Context {
        self.clone().with(account)
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Account {
    pub id: String,
    pub tenant_id: String,
    pub audience: String,
    pub scopes: Vec<String>,
    pub access_token: String,
    pub expires_at: Option<time::OffsetDateTime>,

    #[serde(flatten)]
    pub properties: serde_json::Map<String, serde_json::Value>,
}
