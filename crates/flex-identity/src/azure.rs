use azure_core::{credentials::TokenCredential, http::ClientMethodOptions};
use azure_identity::ClientAssertion;

#[derive(Debug)]
pub struct AzureAccessTokenAssertion {
    scopes: Vec<String>,
    credential: std::sync::Arc<dyn TokenCredential>,
}

impl AzureAccessTokenAssertion {
    pub fn from_credential(credential: impl TokenCredential + 'static, scopes: impl IntoIterator<Item = String>) -> Self {
        Self {
            scopes: scopes.into_iter().collect(),
            credential: std::sync::Arc::new(credential),
        }
    }
}

#[async_trait::async_trait]
impl ClientAssertion for AzureAccessTokenAssertion {
    async fn secret(&self, _: Option<ClientMethodOptions<'_>>) -> azure_core::Result<String> {
        let scopes = self.scopes.iter().map(|v| v.as_str()).collect::<Vec<_>>();

        Ok(self
            .credential
            // "api://AzureADTokenExchange/.default"
            .get_token(&scopes, None)
            .await?
            .token
            .secret()
            .to_string())
    }
}
