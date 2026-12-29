#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentRegistration {
    #[serde(skip_serializing)]
    pub id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_by: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_created_date_time: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_last_modified_date_time: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_identity_id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_identity_blueprint_id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner_ids: Option<Vec<String>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub managed_by_app_id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_agent_id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub originating_store: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_card: Option<serde_json::Value>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub a2a_authorization: Option<serde_json::Value>,

    #[serde(flatten)]
    pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MessagingEndpoint {
    pub agent_identity_blueprint_id: String,
    pub callback_uri: String,
    pub tenant_id: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MessagingEndpointId {
    pub agent_identity_blueprint_id: String,
    pub tenant_id: String,
}
