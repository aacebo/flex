#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Permission {
    pub resource: String,
    pub scopes: std::collections::HashSet<String>,
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct PermissionSet {
    pub application: Vec<Permission>,
    pub delegated: Vec<Permission>,
}

impl PermissionSet {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_empty(&self) -> bool {
        self.application.is_empty() && self.delegated.is_empty()
    }

    pub fn len(&self) -> usize {
        self.application.len() + self.delegated.len()
    }

    pub fn app(mut self, resource: impl Into<String>, scopes: impl IntoIterator<Item = impl Into<String>>) -> Self {
        let resource = resource.into();
        let scopes = scopes.into_iter().map(Into::into);

        if let Some(existing) = self.application.iter_mut().find(|a| a.resource == resource) {
            existing.scopes.extend(scopes);
        } else {
            self.application.push(Permission {
                resource,
                scopes: scopes.collect(),
            });
        }

        self
    }

    pub fn user(mut self, resource: impl Into<String>, scopes: impl IntoIterator<Item = impl Into<String>>) -> Self {
        let resource = resource.into();
        let scopes = scopes.into_iter().map(Into::into);

        if let Some(existing) = self.delegated.iter_mut().find(|a| a.resource == resource) {
            existing.scopes.extend(scopes);
        } else {
            self.delegated.push(Permission {
                resource,
                scopes: scopes.collect(),
            });
        }

        self
    }
}
