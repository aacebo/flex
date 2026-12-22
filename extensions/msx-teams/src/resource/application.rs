/// ## Teams Application
/// [Documentation](https://learn.microsoft.com/en-us/microsoftteams/platform/resources/schema/manifest-schema)
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TeamsApplication {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    pub manifest: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub bot: Option<String>,

    #[serde(flatten)]
    pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}
