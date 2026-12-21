use std::sync::RwLock;

use crate::CoreError;

#[derive(Default)]
pub struct Connections {
    entries: RwLock<std::collections::BTreeMap<String, AccessToken>>,
}

impl std::fmt::Debug for Connections {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Connections").finish_non_exhaustive()
    }
}

impl Connections {
    pub fn get(&self, key: impl AsRef<str>) -> Option<AccessToken> {
        let entries = self.entries.read().ok()?;
        entries
            .get(key.as_ref())
            .filter(|value| value.expires > time::OffsetDateTime::now_utc())
            .cloned()
    }

    pub async fn get_or_build<F: AsyncFnOnce() -> AccessToken>(&self, key: impl AsRef<str>, f: F) -> Option<AccessToken> {
        if let Some(value) = self.get(key.as_ref()) {
            return Some(value);
        }

        let value = f().await;
        let mut entries = self.entries.write().ok()?;

        Some(
            entries
                .entry(key.as_ref().to_string())
                .and_modify(|entry| {
                    if entry.expires <= time::OffsetDateTime::now_utc() {
                        *entry = value.clone();
                    }
                })
                .or_insert(value)
                .clone(),
        )
    }

    pub async fn get_or_try_build<F: AsyncFnOnce() -> Result<AccessToken, Box<dyn std::error::Error>>>(
        &self,
        key: impl AsRef<str>,
        f: F,
    ) -> Result<AccessToken, Box<dyn std::error::Error>> {
        if let Some(value) = self.get(key.as_ref()) {
            return Ok(value);
        }

        let value = f().await?;
        let mut entries = self.entries.write().map_err(CoreError::from_message)?;

        Ok(entries
            .entry(key.as_ref().to_string())
            .and_modify(|entry| {
                if entry.expires <= time::OffsetDateTime::now_utc() {
                    *entry = value.clone();
                }
            })
            .or_insert(value)
            .clone())
    }
}

#[derive(Clone)]
pub struct AccessToken {
    pub token: String,
    pub expires: time::OffsetDateTime,
    pub properties: std::collections::BTreeMap<String, serde_json::Value>,
}

impl std::fmt::Debug for AccessToken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AccessToken")
            .field("expires", &self.expires)
            .finish_non_exhaustive()
    }
}
