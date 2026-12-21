use crate::Merge;

/// ## A365 Messaging Endpoint
/// [Documentation](https://learn.microsoft.com/en-us/microsoft-agent-365/developer/agent-messaging-endpoint)
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct A365MessagingEndpoint {
    pub blueprint: String,
    pub url: String,

    #[serde(flatten)]
    pub extra: indexmap::IndexMap<String, serde_yaml::Value>,
}

impl Merge for A365MessagingEndpoint {
    fn merge(&mut self, other: Self) -> Result<(), Box<dyn std::error::Error>> {
        self.blueprint = other.blueprint;
        self.url = other.url;

        for (key, value) in other.extra {
            if let Some(current) = self.extra.get_mut(&key) {
                current.merge(value)?;
            } else {
                self.extra.insert(key, value);
            }
        }

        Ok(())
    }
}
