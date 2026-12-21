/// ## A365 Messaging Endpoint
/// [Documentation](https://learn.microsoft.com/en-us/microsoft-agent-365/developer/agent-messaging-endpoint)
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct A365MessagingEndpoint {
    pub blueprint: String,
    pub url: String,

    #[serde(flatten)]
    pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}
