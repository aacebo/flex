/// ## A365 Agent Registration
/// [Documentation](https://learn.microsoft.com/en-us/microsoft-365/copilot/extensibility/api/admin-settings/agent-registration/resources/agentregistration)
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct A365AgentRegistration {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub blueprint: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub identity: Option<String>,

    #[serde(default)]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub owners: Vec<String>,

    #[serde(alias = "managedByAppId", skip_serializing_if = "Option::is_none")]
    pub managed_by: Option<String>,

    #[serde(alias = "createdBy", skip_serializing_if = "Option::is_none")]
    pub created_by: Option<String>,

    #[serde(alias = "sourceCreatedDateTime", skip_serializing_if = "Option::is_none")]
    pub source_created_date_time: Option<String>,

    #[serde(alias = "sourceLastModifiedDateTime", skip_serializing_if = "Option::is_none")]
    pub source_last_modified_date_time: Option<String>,

    #[serde(alias = "sourceAgentId", skip_serializing_if = "Option::is_none")]
    pub source_id: Option<String>,

    #[serde(alias = "originatingStore", skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub card: Option<serde_json::Value>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub authorization: Option<serde_json::Value>,

    #[serde(flatten)]
    pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}
