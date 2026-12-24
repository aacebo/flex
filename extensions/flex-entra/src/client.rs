use flex_core::{AccountContext, ApiClient, Context, CoreError};

#[derive(Debug, Clone)]
pub struct EntraClient {
    client: ApiClient,
}

impl EntraClient {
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

    pub fn applications(&self) -> EntraCollection<GraphApplication> {
        EntraCollection::new(&self.client, "applications", None, false)
    }

    pub fn agent_identity_blueprints(&self) -> EntraCollection<GraphAgentIdentityBlueprint> {
        EntraCollection::new(
            &self.client,
            "applications",
            Some("microsoft.graph.agentIdentityBlueprint"),
            false,
        )
    }

    pub fn agent_identities(&self) -> EntraCollection<GraphAgentIdentity> {
        EntraCollection::new(
            &self.client,
            "servicePrincipals",
            Some("microsoft.graph.agentIdentity"),
            false,
        )
    }

    pub fn agent_users(&self) -> EntraCollection<GraphAgentUser> {
        EntraCollection::new(&self.client, "users", Some("microsoft.graph.agentUser"), true)
    }
}

#[derive(Debug, Clone)]
pub struct EntraCollection<T> {
    client: ApiClient,
    collection: &'static str,
    kind: Option<&'static str>,
    cast_before_id: bool,
    marker: std::marker::PhantomData<T>,
}

impl<T: serde::Serialize + serde::de::DeserializeOwned> EntraCollection<T> {
    fn new(client: &ApiClient, collection: &'static str, kind: Option<&'static str>, cast_before_id: bool) -> Self {
        Self {
            client: client.clone(),
            collection,
            kind,
            cast_before_id,
            marker: std::marker::PhantomData,
        }
    }

    fn collection_url(&self) -> Result<reqwest::Url, CoreError> {
        match self.kind {
            Some(kind) => self.client.url(&[self.collection, kind]),
            None => self.client.url(&[self.collection]),
        }
    }

    fn item_url(&self, id: &str, delete: bool) -> Result<reqwest::Url, CoreError> {
        match self.kind {
            Some("microsoft.graph.agentIdentityBlueprint") if delete => self.client.url(&[self.collection, id]),
            Some(kind) if self.cast_before_id => self.client.url(&[self.collection, kind, id]),
            Some(kind) => self.client.url(&[self.collection, id, kind]),
            None => self.client.url(&[self.collection, id]),
        }
    }

    pub async fn list(&self) -> Result<Vec<T>, CoreError> {
        self.client.list(self.collection_url()?).await
    }

    pub async fn get(&self, id: &str) -> Result<T, CoreError> {
        self.client.json(reqwest::Method::GET, self.item_url(id, false)?, None).await
    }

    pub async fn create(&self, input: &T) -> Result<T, CoreError> {
        self.client
            .json(
                reqwest::Method::POST,
                self.collection_url()?,
                Some(serde_json::to_value(input)?),
            )
            .await
    }

    pub async fn update(&self, id: &str, input: &T) -> Result<(), CoreError> {
        self.client
            .request(
                reqwest::Method::PATCH,
                self.item_url(id, false)?,
                Some(serde_json::to_value(input)?),
            )
            .await?;
        Ok(())
    }

    pub async fn delete(&self, id: &str) -> Result<(), CoreError> {
        self.client
            .request(reqwest::Method::DELETE, self.item_url(id, true)?, None)
            .await?;
        Ok(())
    }
}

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
