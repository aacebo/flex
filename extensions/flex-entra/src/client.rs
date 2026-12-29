use flex_core::{ApiClient, Context, CoreError};
use flex_identity::azure;

use crate::{GraphAgentIdentity, GraphAgentIdentityBlueprint, GraphAgentUser, GraphApplication, token};

#[derive(Debug, Clone)]
pub struct EntraClient {
    client: ApiClient,
}

impl EntraClient {
    pub async fn new(context: &Context) -> Result<Self, CoreError> {
        Self::with_permissions(context, &[]).await
    }

    pub(crate) async fn with_permissions(context: &Context, permissions: &[&str]) -> Result<Self, CoreError> {
        Self::with_required_permissions(context, permissions, &[]).await
    }

    pub(crate) async fn with_required_permissions(
        context: &Context,
        permissions: &[&str],
        required: &[&str],
    ) -> Result<Self, CoreError> {
        let scope = format!("{}/.default", azure::GRAPH.uri);
        let credential = token::credential(context, azure::GRAPH.uri, &scope, permissions, required).await?;

        Ok(Self {
            client: ApiClient::new(credential.clone(), &format!("{}/v1.0/", azure::GRAPH.uri), &scope)?,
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
        let url = self.collection_url()?;

        self.client.list(url).await
    }

    pub async fn get(&self, id: &str) -> Result<T, CoreError> {
        let url = self.item_url(id, false)?;

        let response = self
            .client
            .request(reqwest::Method::GET, url, None)
            .await
            .map_err(|err| err.to_string());
        let response = response.map_err(CoreError::from_message)?;

        response.json().await.map_err(CoreError::from_error)
    }

    pub async fn create(&self, input: &T) -> Result<T, CoreError> {
        let url = self.collection_url()?;
        let body = serde_json::to_value(input)?;

        let response = self
            .client
            .request(reqwest::Method::POST, url, Some(body))
            .await
            .map_err(|err| err.to_string());
        let response = response.map_err(CoreError::from_message)?;

        response.json().await.map_err(CoreError::from_error)
    }

    pub async fn update(&self, id: &str, input: &T) -> Result<(), CoreError> {
        let url = self.item_url(id, false)?;
        let body = serde_json::to_value(input)?;

        self.client.request(reqwest::Method::PATCH, url, Some(body)).await?;
        Ok(())
    }

    pub async fn delete(&self, id: &str) -> Result<(), CoreError> {
        let url = self.item_url(id, true)?;

        self.client.request(reqwest::Method::DELETE, url, None).await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn agent_user_paths_match_graph_contract() {
        let credential = flex_identity::azure::AzureStaticTokenCredential::new(&["scope".into()], "token");
        let client = ApiClient::new(std::sync::Arc::new(credential), "https://graph.microsoft.com/v1.0/", "scope").unwrap();
        let collection = EntraCollection::<GraphAgentUser>::new(&client, "users", Some("microsoft.graph.agentUser"), true);

        assert_eq!(
            collection.collection_url().unwrap().as_str(),
            "https://graph.microsoft.com/v1.0/users/microsoft.graph.agentUser"
        );
        assert_eq!(
            collection.item_url("user-id", false).unwrap().as_str(),
            "https://graph.microsoft.com/v1.0/users/microsoft.graph.agentUser/user-id"
        );
    }

    #[test]
    fn blueprint_delete_targets_base_application() {
        let credential = flex_identity::azure::AzureStaticTokenCredential::new(&["scope".into()], "token");
        let client = ApiClient::new(std::sync::Arc::new(credential), "https://graph.microsoft.com/v1.0/", "scope").unwrap();
        let collection = EntraCollection::<GraphAgentIdentityBlueprint>::new(
            &client,
            "applications",
            Some("microsoft.graph.agentIdentityBlueprint"),
            false,
        );

        assert_eq!(
            collection.item_url("blueprint-id", true).unwrap().as_str(),
            "https://graph.microsoft.com/v1.0/applications/blueprint-id"
        );
    }
}
