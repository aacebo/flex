use std::sync::RwLock;

use crate::CoreError;

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
pub struct Connections(RwLock<std::collections::BTreeMap<String, AccessToken>>);

impl Connections {
    pub fn get(&self, key: impl AsRef<str>) -> Option<AccessToken> {
        let entries = self.0.read().ok()?;
        entries.get(key.as_ref()).cloned()
    }

    pub async fn get_or_build<F: AsyncFnOnce() -> AccessToken>(&self, key: impl AsRef<str>, f: F) -> Option<AccessToken> {
        let mut entries = self.0.write().ok()?;

        match entries.get(key.as_ref()) {
            Some(v) => Some(v.clone()),
            None => {
                let value = f().await;
                entries.insert(key.as_ref().to_string(), value.clone());
                Some(value)
            }
        }
    }

    pub async fn get_or_try_build<F: AsyncFnOnce() -> Result<AccessToken, Box<dyn std::error::Error>>>(
        &self,
        key: impl AsRef<str>,
        f: F,
    ) -> Result<AccessToken, Box<dyn std::error::Error>> {
        let mut entries = self.0.write().map_err(|err| CoreError::from_message(err))?;

        match entries.get(key.as_ref()) {
            Some(v) => Ok(v.clone()),
            None => {
                let value = f().await?;
                entries.insert(key.as_ref().to_string(), value.clone());
                Ok(value)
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
