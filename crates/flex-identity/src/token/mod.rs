mod decode;

pub use decode::*;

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
pub struct TokenMap(std::collections::HashMap<String, AccessToken>);

impl TokenMap {
    pub fn find(&self, audience: impl AsRef<str>, scopes: &[String]) -> Option<&AccessToken> {
        self.0
            .get(audience.as_ref())
            .filter(|t| scopes.iter().any(|s| t.scopes.contains(s)))
    }

    pub fn set(&mut self, token: AccessToken) {
        self.0.insert(token.audience.clone(), token);
    }
}

impl FromIterator<AccessToken> for TokenMap {
    fn from_iter<T: IntoIterator<Item = AccessToken>>(iter: T) -> Self {
        Self(iter.into_iter().map(|t| (t.audience.clone(), t)).collect())
    }
}

impl IntoIterator for TokenMap {
    type Item = AccessToken;
    type IntoIter = std::collections::hash_map::IntoValues<String, AccessToken>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_values()
    }
}
