use flex_core::{AccountContext, ApiClient, Context, CoreError};

#[derive(Debug, Clone)]
pub struct A365Client {
    graph: ApiClient,
    messaging: ApiClient,
}

impl A365Client {
    pub async fn new(context: &Context) -> Result<Self, CoreError> {
        let account = context.try_account().await?;
        let mut credential = flex_identity::azure::AzureStaticTokenCredential::new(&account.scopes, &account.access_token);

        if let Some(expires_at) = account.expires_at {
            credential = credential.expires(expires_at);
        }

        let credential = std::sync::Arc::new(credential);

        Ok(Self {
            graph: ApiClient::new(
                credential.clone(),
                "https://graph.microsoft.com/beta/",
                "https://graph.microsoft.com/.default",
            )?,
            messaging: ApiClient::new(
                credential.clone(),
                "https://agent365.svc.cloud.microsoft/",
                "ea9ffc3e-8a23-4a7d-836d-234d7c7565c1/.default",
            )?,
        })
    }

    pub async fn create_registration(&self, input: &AgentRegistration) -> Result<AgentRegistration, CoreError> {
        let url = self.graph.url(&["copilot", "agentRegistrations"])?;
        self.graph
            .json(reqwest::Method::POST, url, Some(serde_json::to_value(input)?))
            .await
    }

    pub async fn get_registration(&self, id: &str) -> Result<AgentRegistration, CoreError> {
        let url = self.graph.url(&["copilot", "agentRegistrations", id])?;
        self.graph.json(reqwest::Method::GET, url, None).await
    }

    pub async fn update_registration(&self, id: &str, input: &AgentRegistration) -> Result<(), CoreError> {
        let url = self.graph.url(&["copilot", "agentRegistrations", id])?;
        self.graph
            .request(reqwest::Method::PATCH, url, Some(serde_json::to_value(input)?))
            .await?;
        Ok(())
    }

    pub async fn delete_registration(&self, id: &str) -> Result<(), CoreError> {
        let url = self.graph.url(&["copilot", "agentRegistrations", id])?;
        self.graph.request(reqwest::Method::DELETE, url, None).await?;
        Ok(())
    }

    pub async fn create_messaging_endpoint(&self, input: &MessagingEndpoint) -> Result<(), CoreError> {
        let url = self.messaging.url(&["agents", "botManagement", "createAgentBlueprint"])?;
        self.messaging
            .request(reqwest::Method::POST, url, Some(serde_json::to_value(input)?))
            .await?;
        Ok(())
    }

    pub async fn delete_messaging_endpoint(&self, input: &MessagingEndpointId) -> Result<(), CoreError> {
        let url = self.messaging.url(&["agents", "botManagement", "deleteAgentBlueprint"])?;
        self.messaging
            .request(reqwest::Method::DELETE, url, Some(serde_json::to_value(input)?))
            .await?;
        Ok(())
    }
}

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
