use azure_core::credentials::{AccessToken, TokenCredential, TokenRequestOptions};

use crate::{ApiCredential, Error};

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
