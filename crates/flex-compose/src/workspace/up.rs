use flex_core::Context;

use crate::{ComposeError, Workspace};

impl Workspace {
    pub async fn up(&self, account_id: uuid::Uuid) -> Result<(), Box<dyn std::error::Error>> {
        let scope = self.manifest.scope();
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

        let mut context = Context::builder()
            .project(&self.manifest.name)
            .tenant(&tenant.external_id)
            .account(&account.external_id);

        if let Some(version) = &self.manifest.version {
            context = context.version(version);
        }

        let context = context.try_build()?;

        for (name, manifest) in &self.manifest.properties.resources {
            let extension = self
                .extensions
                .get(&manifest.kind.namespace)
                .ok_or_else(|| ComposeError::NotFound(format!("Extension `{}` not found", manifest.kind.namespace)))?;

            let resource_extension = extension.as_resource().ok_or_else(|| {
                ComposeError::Compatibility(format!("Extension `{}` is not able to manage resources", extension.name()))
            })?;

            let resource = if let Some(existing) = self.storage.workspace().resources().get_by_name(account.id, name).await? {
                // update
                todo!()
            } else {
                // create
                todo!()
            };
        }

        Ok(())
    }
}
