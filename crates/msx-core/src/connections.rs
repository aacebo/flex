use std::sync::RwLock;

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
pub struct Connections(RwLock<std::collections::BTreeMap<String, AccessToken>>);

impl Connections {
    pub fn get(&self, key: &str) -> Option<AccessToken> {
        let entries = self.0.read().ok()?;
        entries.get(key).cloned()
    }

    pub fn get_or_build<F: FnOnce() -> AccessToken>(&self, key: &str, f: F) -> Option<AccessToken> {
        let mut entries = self.0.write().ok()?;

        match entries.get(key) {
            Some(v) => Some(v.clone()),
            None => {
                let value = f();
                entries.insert(key.to_string(), value.clone());
                Some(value)
            }
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AccessToken {
    pub token: String,
    pub expires: time::OffsetDateTime,

    #[serde(default)]
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub properties: std::collections::BTreeMap<String, serde_json::Value>,
}
