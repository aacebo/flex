use crate::Permissions;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EntraAgentIdentityBlueprint {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    #[serde(default)]
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub permissions: std::collections::BTreeMap<String, Permissions>,
}
