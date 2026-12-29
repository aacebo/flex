use flex_core::{ApiClient, Context, CoreError};
use flex_identity::azure;

use crate::{AgentRegistration, MessagingEndpoint, MessagingEndpointId, token};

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
        let scope = format!("{}/.default", azure::GRAPH.uri);
        let credential = token::credential(&self.context, azure::GRAPH.uri, &scope, permissions, &[]).await?;

        ApiClient::new(credential, &format!("{}/beta/", azure::GRAPH.uri), &scope)
    }

    async fn messaging(&self) -> Result<ApiClient, CoreError> {
        let resource = azure::A365_TOOLING_GATEWAY.id;
        let scope = format!("{resource}/.default");
        let credential = token::credential(&self.context, resource, &scope, &[], &[]).await?;

        ApiClient::new(credential, azure::A365_TOOLING_GATEWAY.uri, &scope)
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
        let resource = azure::TEAMS_DEVELOPER_PORTAL.uri;
        let scope = format!("{resource}/AppDefinitions.ReadWrite");
        let credential = token::credential(&self.context, resource, &scope, &["AppDefinitions.ReadWrite"], &[]).await?;
        let client = ApiClient::new(credential, &format!("{resource}/cosmicprodamer/v1.0/"), &scope)?;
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
