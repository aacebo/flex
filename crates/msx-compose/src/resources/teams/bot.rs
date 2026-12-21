use crate::Merge;

/// ## Teams Bot
/// [Documentation](https://learn.microsoft.com/en-us/microsoftteams/platform/agents-in-teams/configure-delivery-methods-for-agents)
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TeamsBot {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,

    pub identity: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub endpoint: Option<String>,

    #[serde(flatten)]
    pub extra: indexmap::IndexMap<String, serde_yaml::Value>,
}

impl Merge for TeamsBot {
    fn merge(&mut self, other: Self) -> Result<(), Box<dyn std::error::Error>> {
        self.name = other.name.or(self.name.take());
        self.identity = other.identity;
        self.endpoint = other.endpoint.or(self.endpoint.take());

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
