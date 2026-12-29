use flex_identity::PermissionSet;

/// ## Entra Agent User
/// [Documentation](https://learn.microsoft.com/en-us/graph/api/resources/agentuser?view=graph-rest-1.0)
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EntraAgentUser {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,

    pub identity: String,
    #[serde(alias = "userPrincipalName")]
    pub principal: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(alias = "mailNickname")]
    pub nickname: Option<String>,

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
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub permissions: std::collections::BTreeMap<String, PermissionSet>,

    #[serde(flatten)]
    pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}

mod defaults {
    pub fn enabled() -> bool {
        true
    }
}
