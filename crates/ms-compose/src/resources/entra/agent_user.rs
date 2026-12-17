use crate::Permissions;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EntraAgentUser {
    #[serde(default)]
    #[serde(skip_serializing_if = "indexmap::IndexMap::is_empty")]
    pub permissions: indexmap::IndexMap<String, Permissions>,
}
