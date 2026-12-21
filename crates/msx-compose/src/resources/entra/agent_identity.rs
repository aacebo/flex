use crate::{Merge, Permissions};

/// ## Entra Agent Identity
/// [Documentation](https://learn.microsoft.com/en-us/graph/api/resources/agentidentity?view=graph-rest-1.0)
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EntraAgentIdentity {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,

    pub blueprint: String,

    #[serde(default = "defaults::enabled")]
    pub enabled: bool,

    #[serde(default)]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub owners: Vec<String>,

    #[serde(default)]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sponsors: Vec<String>,

    #[serde(default)]
    #[serde(skip_serializing_if = "indexmap::IndexMap::is_empty")]
    pub permissions: indexmap::IndexMap<String, Permissions>,

    #[serde(default)]
    #[serde(skip_serializing_if = "indexmap::IndexMap::is_empty")]
    pub tags: indexmap::IndexMap<String, String>,

    #[serde(flatten)]
    pub extra: indexmap::IndexMap<String, serde_yaml::Value>,
}

impl Merge for EntraAgentIdentity {
    fn merge(&mut self, other: Self) -> Result<(), Box<dyn std::error::Error>> {
        self.name = other.name.or(self.name.take());
        self.blueprint = other.blueprint;
        self.enabled = self.enabled || other.enabled;
        self.tags.extend(other.tags);
        self.owners.extend(other.owners);
        self.sponsors.extend(other.sponsors);
        self.permissions.extend(other.permissions);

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

mod defaults {
    pub fn enabled() -> bool {
        true
    }
}
