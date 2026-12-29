#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphApplication {
    #[serde(skip_serializing)]
    pub id: Option<String>,

    #[serde(skip_serializing)]
    pub app_id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub sign_in_audience: Option<String>,

    #[serde(flatten)]
    pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphAgentIdentityBlueprint {
    #[serde(skip_serializing)]
    pub id: Option<String>,

    #[serde(skip_serializing)]
    pub app_id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    #[serde(rename = "owners@odata.bind", skip_serializing_if = "Option::is_none")]
    pub owners: Option<Vec<String>>,

    #[serde(rename = "sponsors@odata.bind", skip_serializing_if = "Option::is_none")]
    pub sponsors: Option<Vec<String>>,

    #[serde(flatten)]
    pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphAgentIdentity {
    #[serde(skip_serializing)]
    pub id: Option<String>,

    #[serde(skip_serializing)]
    pub app_id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_identity_blueprint_id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_enabled: Option<bool>,

    #[serde(rename = "sponsors@odata.bind", skip_serializing_if = "Option::is_none")]
    pub sponsors: Option<Vec<String>>,

    #[serde(flatten)]
    pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphAgentUser {
    #[serde(skip_serializing)]
    pub id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub identity_parent_id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_principal_name: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub mail_nickname: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_enabled: Option<bool>,

    #[serde(flatten)]
    pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}
