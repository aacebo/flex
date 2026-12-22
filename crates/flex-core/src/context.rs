use crate::CoreError;

#[derive(Debug, Clone)]
pub struct Context {
    project: String,
    version: Option<String>,
    tenant_id: String,
    account_id: String,
}

impl Context {
    pub fn builder() -> ContextBuilder {
        ContextBuilder::default()
    }

    pub fn project(&self) -> &str {
        &self.project
    }

    pub fn version(&self) -> Option<&str> {
        self.version.as_deref()
    }

    pub fn tenant_id(&self) -> &str {
        &self.tenant_id
    }

    pub fn account_id(&self) -> &str {
        &self.account_id
    }
}

#[derive(Default)]
pub struct ContextBuilder {
    project: Option<String>,
    version: Option<String>,
    tenant_id: Option<String>,
    account_id: Option<String>,
}

impl ContextBuilder {
    pub fn project(mut self, name: impl std::fmt::Display) -> Self {
        self.project = Some(name.to_string());
        self
    }

    pub fn version(mut self, version: impl std::fmt::Display) -> Self {
        self.version = Some(version.to_string());
        self
    }

    pub fn tenant(mut self, tenant_id: impl std::fmt::Display) -> Self {
        self.tenant_id = Some(tenant_id.to_string());
        self
    }

    pub fn account(mut self, account_id: impl std::fmt::Display) -> Self {
        self.account_id = Some(account_id.to_string());
        self
    }

    pub fn try_build(self) -> Result<Context, CoreError> {
        Ok(Context {
            project: self.project.ok_or(CoreError::from_message("project is required"))?,
            version: self.version,
            tenant_id: self.tenant_id.ok_or(CoreError::from_message("tenant_id is required"))?,
            account_id: self.account_id.ok_or(CoreError::from_message("account_id is required"))?,
        })
    }
}
