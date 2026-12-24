use flex_core::{AccountContext, Context};
use flex_storage::StorageContext;

use crate::{ComposeError, Workspace};

impl Workspace {
    pub async fn up(&self, account_id: uuid::Uuid) -> Result<(), Box<dyn std::error::Error>> {
        let account = self
            .storage
            .system()
            .accounts()
            .get_by_id(account_id)
            .await?
            .ok_or_else(|| ComposeError::NotFound(format!("Account with id `{account_id}`")))?;

        let tenant = self
            .storage
            .system()
            .tenants()
            .get_by_id(account.tenant_id)
            .await?
            .ok_or_else(|| ComposeError::NotFound(format!("Tenant with id `{}`", account.tenant_id)))?;

        let token = self
            .storage
            .system()
            .tokens()
            .get_by_account_id(account.id)
            .await?
            .into_iter()
            .find_map(|token| match token.expires_at {
                None => Some(token),
                Some(expires_at) if expires_at > time::OffsetDateTime::now_utc() => Some(token),
                _ => None,
            });

        let Some(token) = token else {
            return Err(ComposeError::Unauthorized(format!(
                "Token not found for account `{}`, use `flex login` to sign in.",
                account.name
            ))
            .into());
        };

        let context = Context::new()
            .with_key("project", self.manifest.name.clone())
            .with_key("version", self.manifest.version.clone())
            .with_storage(self.storage.as_ref().clone())
            .with_account(flex_core::Account {
                id: account.external_id.clone(),
                tenant_id: tenant.external_id.clone(),
                scopes: token.scopes.into_inner(),
                access_token: token.access_token,
                expires_at: token.expires_at,
                properties: account.properties.clone(),
            });

        for (name, manifest) in &self.manifest.properties.resources {
            let extension = self
                .extensions
                .get(&manifest.kind.namespace)
                .ok_or_else(|| ComposeError::NotFound(format!("Extension `{}` not found", manifest.kind.namespace)))?;

            let resource_extension = extension.as_resource().ok_or_else(|| {
                ComposeError::Compatibility(format!("Extension `{}` is not able to manage resources", extension.name()))
            })?;

            let _resource = if let Some(existing) = self.storage.workspace().resources().get_by_name(account.id, name).await? {
                let res = resource_extension
                    .update(
                        &context,
                        &existing.external_id,
                        flex_core::ResourceRequest {
                            name: manifest.name.clone(),
                            kind: manifest.kind.clone(),
                            properties: manifest.properties.clone(),
                        },
                    )
                    .await?;

                self.storage
                    .workspace()
                    .resources()
                    .update(
                        existing.id,
                        flex_workspace::ResourceUpdate {
                            name: Some(&res.name),
                            properties: Some(&res.properties),
                        },
                    )
                    .await?
            } else {
                let res = resource_extension
                    .create(
                        &context,
                        flex_core::ResourceRequest {
                            name: manifest.name.clone(),
                            kind: manifest.kind.clone(),
                            properties: manifest.properties.clone(),
                        },
                    )
                    .await?;

                self.storage
                    .workspace()
                    .resources()
                    .create(flex_workspace::ResourceCreate {
                        account_id: account.id,
                        external_id: &res.id,
                        name: &res.name,
                        kind: &res.kind.to_string(),
                        properties: Some(&res.properties),
                    })
                    .await?
            };
        }

        Ok(())
    }
}
