#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EntraAgentIdentityBlueprint {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}
