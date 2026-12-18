use crate::{Merge, Permissions};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EntraAgentIdentityBlueprint {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    #[serde(default)]
    #[serde(skip_serializing_if = "indexmap::IndexMap::is_empty")]
    pub permissions: indexmap::IndexMap<String, Permissions>,
}

impl Merge for EntraAgentIdentityBlueprint {
    fn merge(&mut self, other: Self) -> Result<(), Box<dyn std::error::Error>> {
        self.permissions.extend(other.permissions);
        Ok(())
    }
}
