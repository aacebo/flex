use flex_core::{AccountContext, Context, CoreError};
use flex_identity::token::AccessToken;
use flex_schema::Validate;
use flex_storage::{system::SystemStorageContext, workspace::WorkspaceStorageContext};

use crate::{ComposeError, ProjectStorageLocation, Render, ScopeContext, Workspace};

impl Workspace {
    pub async fn up(
        &mut self,
        context: &Context,
        tenant_id: uuid::Uuid,
        account_id: uuid::Uuid,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let system_storage = context.try_system_storage().await?;
        let appdir = context.try_get_by_key::<std::path::PathBuf>("app.directory").await?;
        let project = if let Some(existing) = system_storage.projects().get_by_path(&self.path).await? {
            let Some(directory) = existing.path.parent() else {
                return Err(ComposeError::NotFound("Project directory not found".into()).into());
            };

            let storage = match &self.manifest.storage {
                None => appdir.join("projects").join(format!("{}.db", existing.id.simple())),
                Some(ProjectStorageLocation::Local) => directory.join(".flex").join("storage.db"),
                Some(ProjectStorageLocation::Custom(path)) => path.clone(),
            };

            system_storage
                .projects()
                .update(
                    existing.id,
                    flex_storage::system::ProjectUpdate {
                        path: Some(&self.path),
                        name: Some(&self.manifest.name),
                        version: self.manifest.version.as_deref(),
                        storage: Some(&storage),
                        ..Default::default()
                    },
                )
                .await?
        } else {
            let project_id = uuid::Uuid::new_v4();

            let Some(directory) = self.path.parent() else {
                return Err(ComposeError::NotFound("Project directory not found".into()).into());
            };

            let storage = match &self.manifest.storage {
                None => appdir.join("projects").join(format!("{}.db", project_id.simple())),
                Some(ProjectStorageLocation::Local) => directory.join(".flex").join("storage.db"),
                Some(ProjectStorageLocation::Custom(path)) => path.clone(),
            };

            system_storage
                .projects()
                .create(flex_storage::system::ProjectCreate {
                    id: Some(&project_id),
                    path: &self.path,
                    name: &self.manifest.name,
                    version: self.manifest.version.as_deref(),
                    storage: &storage,
                    properties: None,
                })
                .await?
        };

        let workspace_storage = flex_storage::workspace::connect(&project.storage).await?;
        let tenant = system_storage
            .tenants()
            .get_by_id(tenant_id)
            .await?
            .ok_or_else(|| ComposeError::NotFound(format!("Tenant with id `{}`", tenant_id)))?;

        let account = system_storage
            .accounts()
            .get_by_tenant_account_id(tenant.id, account_id)
            .await?
            .ok_or_else(|| {
                ComposeError::NotFound(format!(
                    "Account with id `{account_id}` not found in tenant with id `{tenant_id}`"
                ))
            })?;

        let tokens = system_storage
            .tokens()
            .get_by_tenant_account_id(tenant.id, account.id)
            .await?;

        let root = self.scope()?;
        let mut error = CoreError::default();

        if let Some(serde_json::Value::Object(object)) = root.get("env") {
            for (name, schema) in &self.manifest.properties.vars {
                let Some(value) = object.get(name) else { continue };

                if let Err(err) = schema.validate("", value) {
                    error = error.error(ComposeError::Validation(err.to_string()));
                }
            }
        }

        if !error.is_empty() {
            return Err(error.into());
        }

        let parent = root.child("resources")?;
        let context = context
            .clone()
            .with_key("project.name", self.manifest.name.clone())
            .with_key("project.version", self.manifest.version.clone())
            .with_workspace_storage(workspace_storage.clone())
            .with_scope(parent.clone())
            .with_account(flex_core::Account {
                id: account.external_id.clone(),
                tenant_id: tenant.external_id.clone(),
                name: account.name.clone(),
                tokens: tokens
                    .into_iter()
                    .map(|token| AccessToken {
                        audience: token.audience.clone(),
                        scopes: token.scopes.into_inner(),
                        access_token: token.access_token,
                        expires_at: token.expires_at,
                        properties: Default::default(),
                    })
                    .collect(),
                properties: account.properties.clone(),
            });

        for (name, manifest) in &mut self.manifest.properties.resources {
            let scope = parent.child(name)?;
            let context = context.with_scope(scope.clone());
            let extension = self
                .extensions
                .get(&manifest.kind.namespace)
                .ok_or_else(|| ComposeError::NotFound(format!("Extension `{}` not found", manifest.kind.namespace)))?;

            let resource_extension = extension.as_resource().ok_or_else(|| {
                ComposeError::Compatibility(format!("Extension `{}` is not able to manage resources", extension.name()))
            })?;

            manifest.render(&context).await?;

            let resource_name = manifest
                .name
                .clone()
                .unwrap_or_else(|| format!("{}-{}", self.manifest.name, name));

            let _resource = if let Some(existing) = workspace_storage.resources().get_by_name(account.id, &resource_name).await? {
                let res = resource_extension
                    .update(
                        &context,
                        &existing.external_id,
                        flex_core::ResourceRequest {
                            name: resource_name,
                            kind: manifest.kind.clone(),
                            properties: manifest.properties.clone(),
                        },
                    )
                    .await?;

                parent.set(name, serde_json::to_value(&res)?);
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
                            name: resource_name,
                            kind: manifest.kind.clone(),
                            properties: manifest.properties.clone(),
                        },
                    )
                    .await?;

                parent.set(name, serde_json::to_value(&res)?);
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
