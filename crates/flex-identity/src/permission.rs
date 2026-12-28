#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd, serde::Serialize, serde::Deserialize)]
pub struct Permission {
    /// ex. `00000003-0000-0000-c000-000000000000`
    pub id: String,

    /// ex. `https://graph.microsoft.com`
    pub name: String,

    /// ex. `["AppCatalog.ReadWrite.All"]`
    pub scopes: std::collections::BTreeSet<String>,
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct Permissions {
    pub application: std::collections::BTreeSet<Permission>,
    pub delegated: std::collections::BTreeSet<Permission>,
}

impl Permissions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn app(
        mut self,
        id: impl Into<String>,
        name: impl Into<String>,
        scopes: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        let id = id.into();

        self.application.insert(Permission {
            id,
            name: name.into(),
            scopes: scopes.into_iter().map(Into::into).collect(),
        });

        self
    }

    pub fn user(
        mut self,
        id: impl Into<String>,
        name: impl Into<String>,
        scopes: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.delegated.insert(Permission {
            id: id.into(),
            name: name.into(),
            scopes: scopes.into_iter().map(Into::into).collect(),
        });

        self
    }
}
