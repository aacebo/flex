use azure_core::credentials::TokenCredential;

use flex_core::{AccessToken, ApiCredential, Context, CoreError};

#[derive(Debug)]
pub(crate) struct DeveloperCredential {
    credential: std::sync::Arc<azure_identity::DeveloperToolsCredential>,
}

impl DeveloperCredential {
    pub fn new() -> Result<Self, CoreError> {
        Ok(Self {
            credential: azure_identity::DeveloperToolsCredential::new(None).map_err(CoreError::from_error)?,
        })
    }
}

#[async_trait::async_trait]
impl ApiCredential for DeveloperCredential {
    async fn token(&self, context: &Context, scope: &str) -> Result<String, CoreError> {
        let key = format!("entra:{scope}");
        let token = context
            .connections()
            .get_or_try_build(key, async || {
                let token = self.credential.get_token(&[scope], None).await?;

                Ok(AccessToken {
                    token: token.token.secret().to_string(),
                    expires: token.expires_on - time::Duration::seconds(60),
                    properties: Default::default(),
                })
            })
            .await
            .map_err(CoreError::from_error)?;

        Ok(token.token)
    }
}
