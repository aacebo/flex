#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct Permissions {
    pub application: Scopes,
    pub delegated: Scopes,
}

impl Permissions {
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

        if let Some(existing) = self.application.get_mut(&resource) {
            existing.extend(scopes);
        } else {
            self.application.insert(resource, scopes.collect());
        }

        self
    }

    pub fn user(mut self, resource: impl Into<String>, scopes: impl IntoIterator<Item = impl Into<String>>) -> Self {
        let resource = resource.into();
        let scopes = scopes.into_iter().map(Into::into);

        if let Some(existing) = self.delegated.get_mut(&resource) {
            existing.extend(scopes);
        } else {
            self.delegated.insert(resource, scopes.collect());
        }

        self
    }
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
pub struct Scopes(std::collections::HashMap<String, std::collections::HashSet<String>>);

impl Scopes {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn contains(&self, resource: &str, scopes: impl Iterator<Item = String>) -> bool {
        let Some(existing) = self.0.get(resource) else { return false };
        let scopes = std::collections::HashSet::from_iter(scopes);
        scopes.is_subset(existing)
    }

    pub fn put(&mut self, resource: &str, scopes: impl IntoIterator<Item = String>) {
        if let Some(existing) = self.0.get_mut(resource) {
            existing.extend(scopes);
        } else {
            self.0.insert(resource.to_string(), scopes.into_iter().collect());
        }
    }
}

impl std::ops::Deref for Scopes {
    type Target = std::collections::HashMap<String, std::collections::HashSet<String>>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for Scopes {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
