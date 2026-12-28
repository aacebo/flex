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
    pub name: String,
    pub tokens: AccessTokenSet,

    #[serde(flatten)]
    pub properties: serde_json::Map<String, serde_json::Value>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AccessToken {
    pub audience: String,
    pub scopes: Vec<String>,
    pub access_token: String,
    pub expires_at: Option<time::OffsetDateTime>,

    #[serde(flatten)]
    pub properties: serde_json::Map<String, serde_json::Value>,
}

impl Eq for AccessToken {}

impl PartialEq for AccessToken {
    fn eq(&self, other: &Self) -> bool {
        self.audience == other.audience && other.scopes.iter().all(|scope| self.scopes.contains(scope))
    }
}

impl std::hash::Hash for AccessToken {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.audience.hash(state);
        self.scopes.hash(state);
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
pub struct AccessTokenSet(std::collections::HashSet<AccessToken>);

impl AccessTokenSet {
    pub fn find(&self, audience: impl AsRef<str>, scopes: &[String]) -> Option<&AccessToken> {
        self.0
            .iter()
            .find(|token| token.audience == audience.as_ref() && scopes.into_iter().any(|s| token.scopes.contains(s)))
    }
}

impl FromIterator<AccessToken> for AccessTokenSet {
    fn from_iter<T: IntoIterator<Item = AccessToken>>(iter: T) -> Self {
        Self(iter.into_iter().collect())
    }
}

impl IntoIterator for AccessTokenSet {
    type Item = AccessToken;
    type IntoIter = std::collections::hash_set::IntoIter<AccessToken>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd, serde::Serialize, serde::Deserialize)]
pub struct Permission {
    pub resource: String,
    pub scopes: Vec<String>,
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct Permissions {
    pub application: Vec<Permission>,
    pub delegated: Vec<Permission>,
}

impl Permissions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn app(mut self, resource: impl Into<String>, scopes: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.application.push(Permission {
            resource: resource.into(),
            scopes: scopes.into_iter().map(Into::into).collect(),
        });

        self
    }

    pub fn user(mut self, resource: impl Into<String>, scopes: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.delegated.push(Permission {
            resource: resource.into(),
            scopes: scopes.into_iter().map(Into::into).collect(),
        });

        self
    }
}
