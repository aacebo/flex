use flex_core::{ApiClient, Context, CoreError};

use crate::token;

#[derive(Debug, Clone)]
pub struct TeamsClient {
    client: ApiClient,
}

impl TeamsClient {
    pub async fn new(context: &Context) -> Result<Self, CoreError> {
        Self::with_permissions(context, &[]).await
    }

    pub(crate) async fn with_permissions(context: &Context, permissions: &[&str]) -> Result<Self, CoreError> {
        let credential = token::credential(
            context,
            token::GRAPH,
            "https://graph.microsoft.com/.default",
            permissions,
            &[],
        )
        .await?;

        Ok(Self {
            client: ApiClient::new(
                credential.clone(),
                "https://graph.microsoft.com/v1.0/",
                "https://graph.microsoft.com/.default",
            )?,
        })
    }

    pub async fn list_applications(&self) -> Result<Vec<TeamsApp>, CoreError> {
        let url = self.client.url(&["appCatalogs", "teamsApps"])?;
        self.client.list(url).await
    }

    pub async fn get_application(&self, id: &str) -> Result<TeamsApp, CoreError> {
        let url = self.client.url(&["appCatalogs", "teamsApps", id])?;
        self.client.json(reqwest::Method::GET, url, None).await
    }

    pub async fn create_application(&self, package: Vec<u8>) -> Result<TeamsApp, CoreError> {
        let url = self.client.url(&["appCatalogs", "teamsApps"])?;
        let response = self
            .client
            .send(reqwest::Method::POST, url, Some(("application/zip", package)))
            .await
            .map_err(|err| err.to_string());
        let response = response.map_err(CoreError::from_message)?;

        response.json().await.map_err(CoreError::from_error)
    }

    pub async fn update_application(&self, id: &str, package: Vec<u8>) -> Result<(), CoreError> {
        let url = self.client.url(&["appCatalogs", "teamsApps", id, "appDefinitions"])?;
        self.client
            .send(reqwest::Method::POST, url, Some(("application/zip", package)))
            .await?;
        Ok(())
    }

    pub async fn delete_application(&self, id: &str) -> Result<(), CoreError> {
        let url = self.client.url(&["appCatalogs", "teamsApps", id])?;
        self.client.request(reqwest::Method::DELETE, url, None).await?;
        Ok(())
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamsApp {
    pub id: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub distribution_method: Option<String>,

    #[serde(flatten)]
    pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone)]
pub(crate) struct TeamsPortalClient {
    client: ApiClient,
}

impl TeamsPortalClient {
    pub(crate) async fn new(context: &Context) -> Result<Self, CoreError> {
        let resource = "https://dev.teams.microsoft.com";
        let scope = "https://dev.teams.microsoft.com/AppDefinitions.ReadWrite";
        let credential = token::credential(context, resource, scope, &["AppDefinitions.ReadWrite"], &[]).await?;
        let client = ApiClient::new(credential, "https://dev.teams.microsoft.com/cosmicprodamer/v1.0/", scope)?;

        Ok(Self { client })
    }

    pub(crate) async fn create_bot(&self, input: &BotRegistration) -> Result<BotRegistration, CoreError> {
        let url = self.client.url(&["botregistrations"])?;
        let body = serde_json::to_value(input)?;
        let response = self
            .client
            .request(reqwest::Method::POST, url, Some(body))
            .await
            .map_err(|err| err.to_string());
        let response = response.map_err(CoreError::from_message)?;

        response.json().await.map_err(CoreError::from_error)
    }

    pub(crate) async fn get_bot(&self, id: &str) -> Result<BotRegistration, CoreError> {
        let url = self.client.url(&["botregistrations", id])?;
        let response = self
            .client
            .request(reqwest::Method::GET, url, None)
            .await
            .map_err(|err| err.to_string());
        let response = response.map_err(CoreError::from_message)?;

        response.json().await.map_err(CoreError::from_error)
    }

    pub(crate) async fn update_bot(&self, id: &str, input: &BotRegistration) -> Result<BotRegistration, CoreError> {
        let url = self.client.url(&["botregistrations", id])?;
        let body = serde_json::to_value(input)?;
        let response = self
            .client
            .request(reqwest::Method::PUT, url, Some(body))
            .await
            .map_err(|err| err.to_string());
        let response = response.map_err(CoreError::from_message)?;

        response.json().await.map_err(CoreError::from_error)
    }

    pub(crate) async fn delete_bot(&self, id: &str) -> Result<(), CoreError> {
        let url = self.client.url(&["botregistrations", id])?;
        self.client.request(reqwest::Method::DELETE, url, None).await?;

        Ok(())
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BotRegistration {
    pub bot_id: String,
    pub name: String,
    pub messaging_endpoint: String,
    pub calling_endpoint: Option<String>,
    pub description: String,
    pub configured_channels: Vec<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_single_tenant: Option<bool>,

    #[serde(flatten)]
    pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bot_registration_matches_developer_portal_contract() {
        let input = BotRegistration {
            bot_id: "bot-id".into(),
            name: "Example".into(),
            messaging_endpoint: "https://example.com/messages".into(),
            calling_endpoint: Some(String::new()),
            description: String::new(),
            configured_channels: vec!["msteams".into()],
            is_single_tenant: Some(true),
            extra: Default::default(),
        };
        let body = serde_json::to_value(&input).unwrap();

        assert_eq!(body["botId"], "bot-id");
        assert_eq!(body["messagingEndpoint"], "https://example.com/messages");
        assert_eq!(body["configuredChannels"], serde_json::json!(["msteams"]));
        assert_eq!(body["isSingleTenant"], true);
    }
}
