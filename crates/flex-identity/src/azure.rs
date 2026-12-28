use azure_core::{
    credentials::{AccessToken, TokenCredential, TokenRequestOptions},
    http::ClientMethodOptions,
};
use azure_identity::ClientAssertion;

use crate::{ApiCredential, Application, Error};

pub const GRAPH: Application = Application {
    id: "00000003-0000-0000-c000-000000000000",
    name: "Microsoft Graph",
    uri: "https://graph.microsoft.com",
};

pub const AZURE_RESOURCE_MANAGER: Application = Application {
    id: "797f4846-ba00-4fd7-ba43-dac1f8f63013",
    name: "Azure Resource Manager",
    uri: "https://management.azure.com",
};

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

        Ok(self.credential.get_token(&scopes, None).await?.token.secret().to_string())
    }
}

#[derive(Debug)]
pub struct AzureStaticTokenCredential {
    scopes: Vec<String>,
    access_token: String,
    expires_at: Option<time::OffsetDateTime>,
}

impl AzureStaticTokenCredential {
    pub fn new(scopes: &[String], access_token: impl std::fmt::Display) -> Self {
        Self {
            scopes: scopes.to_vec(),
            access_token: access_token.to_string(),
            expires_at: None,
        }
    }

    pub fn expires(mut self, expires_at: time::OffsetDateTime) -> Self {
        self.expires_at = Some(expires_at);
        self
    }
}

#[async_trait::async_trait]
impl TokenCredential for AzureStaticTokenCredential {
    async fn get_token(&self, scopes: &[&str], _options: Option<TokenRequestOptions<'_>>) -> azure_core::Result<AccessToken> {
        if self.scopes != scopes {
            return Err(azure_core::Error::new(
                azure_core::error::ErrorKind::Credential,
                Error::Scopes {
                    expected: self.scopes.join(", "),
                    found: scopes.join(", "),
                },
            ));
        }

        Ok(AccessToken {
            token: self.access_token.clone().into(),
            expires_on: self
                .expires_at
                .unwrap_or(time::OffsetDateTime::now_utc() + time::Duration::days(3)),
        })
    }
}

#[async_trait::async_trait]
impl ApiCredential for AzureStaticTokenCredential {
    async fn token(&self, scopes: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
        if self.scopes != scopes {
            return Err(Error::Scopes {
                expected: self.scopes.join(", "),
                found: scopes.join(", "),
            }
            .into());
        }

        Ok(self.access_token.clone())
    }
}
