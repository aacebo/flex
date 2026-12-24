use flex_core::{AccountContext, Context};
use flex_storage::{system::SystemStorageContext, workspace::WorkspaceStorageContext};

use crate::{ComposeError, Workspace};

impl Workspace {
    pub async fn up(&self, context: &Context, account_id: uuid::Uuid) -> Result<(), Box<dyn std::error::Error>> {
        let system_storage = context.try_system_storage().await?;
        let project = if let Some(v) = system_storage.projects().get_by_path(&self.path).await? {
            system_storage
                .projects()
                .update(
                    v.id,
                    flex_storage::system::ProjectUpdate {
                        name: Some(&self.manifest.name),
                        version: self.manifest.version.as_deref(),
                        ..Default::default()
                    },
                )
                .await?
        } else {
            system_storage
                .projects()
                .create(flex_storage::system::ProjectCreate {
                    path: &self.path.display().to_string(),
                    name: &self.manifest.name,
                    version: self.manifest.version.as_deref(),
                    properties: None,
                })
                .await?
        };

        let appdir = context.try_get_by_key::<std::path::PathBuf>("app.directory").await?;
        let workspace_storage = flex_storage::workspace::connect(appdir.as_ref(), project.id).await?;
        let account = system_storage
            .accounts()
            .get_by_id(account_id)
            .await?
            .ok_or_else(|| ComposeError::NotFound(format!("Account with id `{account_id}`")))?;

        let tenant = system_storage
            .tenants()
            .get_by_id(account.tenant_id)
            .await?
            .ok_or_else(|| ComposeError::NotFound(format!("Tenant with id `{}`", account.tenant_id)))?;

        let token = system_storage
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

        let context = context
            .clone()
            .with_key("project.name", self.manifest.name.clone())
            .with_key("project.version", self.manifest.version.clone())
            .with_workspace_storage(workspace_storage.clone())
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

            let _resource = if let Some(existing) = workspace_storage.resources().get_by_name(account.id, name).await? {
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

                workspace_storage
                    .resources()
                    .update(
                        existing.id,
                        flex_storage::workspace::ResourceUpdate {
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

                workspace_storage
                    .resources()
                    .create(flex_storage::workspace::ResourceCreate {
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
