use flex_identity::PermissionSet;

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
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub permissions: std::collections::BTreeMap<String, PermissionSet>,

    #[serde(default)]
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub tags: std::collections::BTreeMap<String, String>,

    #[serde(flatten)]
    pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}

mod defaults {
    pub fn enabled() -> bool {
        true
    }
}
