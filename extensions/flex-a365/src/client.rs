use flex_core::{ApiClient, Context, CoreError};

use crate::token;

#[derive(Debug, Clone)]
pub struct A365Client {
    context: Context,
}

impl A365Client {
    pub async fn new(context: &Context) -> Result<Self, CoreError> {
        Ok(Self {
            context: context.clone(),
        })
    }

    async fn graph(&self, permissions: &[&str]) -> Result<ApiClient, CoreError> {
        let scope = "https://graph.microsoft.com/.default";
        let credential = token::credential(&self.context, token::GRAPH, scope, permissions, &[]).await?;

        ApiClient::new(credential, "https://graph.microsoft.com/beta/", scope)
    }

    async fn messaging(&self) -> Result<ApiClient, CoreError> {
        let resource = "ea9ffc3e-8a23-4a7d-836d-234d7c7565c1";
        let scope = "ea9ffc3e-8a23-4a7d-836d-234d7c7565c1/.default";
        let credential = token::credential(&self.context, resource, scope, &[], &[]).await?;

        ApiClient::new(credential, "https://agent365.svc.cloud.microsoft/", scope)
    }

    pub async fn create_registration(&self, input: &AgentRegistration) -> Result<AgentRegistration, CoreError> {
        let graph = self.graph(&["AgentRegistration.ReadWrite.All"]).await?;
        let url = graph.url(&["copilot", "agentRegistrations"])?;
        let body = serde_json::to_value(input)?;
        let response = graph
            .request(reqwest::Method::POST, url, Some(body))
            .await
            .map_err(|err| err.to_string());
        let response = response.map_err(CoreError::from_message)?;

        response.json().await.map_err(CoreError::from_error)
    }

    pub async fn get_registration(&self, id: &str) -> Result<AgentRegistration, CoreError> {
        let graph = self
            .graph(&["AgentRegistration.Read.All", "AgentRegistration.ReadWrite.All"])
            .await?;
        let url = graph.url(&["copilot", "agentRegistrations", id])?;
        let response = graph
            .request(reqwest::Method::GET, url, None)
            .await
            .map_err(|err| err.to_string());
        let response = response.map_err(CoreError::from_message)?;

        response.json().await.map_err(CoreError::from_error)
    }

    pub async fn update_registration(&self, id: &str, input: &AgentRegistration) -> Result<(), CoreError> {
        let graph = self.graph(&["AgentRegistration.ReadWrite.All"]).await?;
        let url = graph.url(&["copilot", "agentRegistrations", id])?;
        let body = serde_json::to_value(input)?;
        graph.request(reqwest::Method::PATCH, url, Some(body)).await?;
        Ok(())
    }

    pub async fn delete_registration(&self, id: &str) -> Result<(), CoreError> {
        let graph = self.graph(&["AgentRegistration.ReadWrite.All"]).await?;
        let url = graph.url(&["copilot", "agentRegistrations", id])?;
        graph.request(reqwest::Method::DELETE, url, None).await?;
        Ok(())
    }

    pub async fn create_messaging_endpoint(&self, input: &MessagingEndpoint) -> Result<(), CoreError> {
        let messaging = self.messaging().await?;
        let url = messaging.url(&["agents", "botManagement", "createAgentBlueprint"])?;
        let body = serde_json::to_value(input)?;
        messaging.request(reqwest::Method::POST, url, Some(body)).await?;
        Ok(())
    }

    pub async fn update_messaging_endpoint(&self, blueprint_id: &str, callback_uri: &str) -> Result<(), CoreError> {
        let resource = "https://dev.teams.microsoft.com";
        let scope = "https://dev.teams.microsoft.com/AppDefinitions.ReadWrite";
        let credential = token::credential(&self.context, resource, scope, &["AppDefinitions.ReadWrite"], &[]).await?;
        let client = ApiClient::new(credential, "https://dev.teams.microsoft.com/cosmicprodamer/v1.0/", scope)?;
        let url = client.url(&["agentblueprints", blueprint_id, "backendConfiguration"])?;
        let body = serde_json::json!({
            "type": "apiBased",
            "apiBased": { "callbackUri": callback_uri },
            "botBased": null,
        });
        client.request(reqwest::Method::PUT, url, Some(body)).await?;

        Ok(())
    }

    pub async fn delete_messaging_endpoint(&self, input: &MessagingEndpointId) -> Result<(), CoreError> {
        let messaging = self.messaging().await?;
        let url = messaging.url(&["agents", "botManagement", "deleteAgentBlueprint"])?;
        let body = serde_json::to_value(input)?;
        messaging.request(reqwest::Method::DELETE, url, Some(body)).await?;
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
