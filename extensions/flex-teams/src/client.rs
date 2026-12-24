use flex_core::{AccountContext, ApiClient, Context, CoreError};

#[derive(Debug, Clone)]
pub struct TeamsClient {
    client: ApiClient,
}

impl TeamsClient {
    pub async fn new(context: &Context) -> Result<Self, CoreError> {
        let account = context.try_account().await?;
        let mut credential = flex_identity::azure::AzureStaticTokenCredential::new(&account.scopes, &account.access_token);

        if let Some(expires_at) = account.expires_at {
            credential = credential.expires(expires_at);
        }

        let credential = std::sync::Arc::new(credential);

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
        self.client
            .send(reqwest::Method::POST, url, Some(("application/zip", package)))
            .await?
            .json()
            .await
            .map_err(CoreError::from_error)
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
