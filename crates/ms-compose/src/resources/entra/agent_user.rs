use crate::Permissions;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EntraAgentUser {
    #[serde(default)]
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub permissions: std::collections::BTreeMap<String, Permissions>,
}
