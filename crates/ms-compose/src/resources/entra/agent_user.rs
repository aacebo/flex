use crate::{Merge, Permissions};

/// ## Entra Agent User
/// [Documentation](https://learn.microsoft.com/en-us/graph/api/resources/agentuser?view=graph-rest-1.0)
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EntraAgentUser {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,

    pub identity: String,
    pub principal: String,

    #[serde(default = "defaults::enabled")]
    pub enabled: bool,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub department: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub manager: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,

    #[serde(default)]
    #[serde(skip_serializing_if = "indexmap::IndexMap::is_empty")]
    pub permissions: indexmap::IndexMap<String, Permissions>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CompiledEntraAgentUser {
    pub name: String,
    pub identity: uuid::Uuid,
    pub principal: String,

    #[serde(default = "defaults::enabled")]
    pub enabled: bool,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub department: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub manager: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,

    #[serde(default)]
    #[serde(skip_serializing_if = "indexmap::IndexMap::is_empty")]
    pub permissions: indexmap::IndexMap<String, Permissions>,
}

impl Merge for EntraAgentUser {
    fn merge(&mut self, other: Self) -> Result<(), Box<dyn std::error::Error>> {
        self.permissions.extend(other.permissions);
        Ok(())
    }
}

mod defaults {
    pub fn enabled() -> bool {
        true
    }
}
