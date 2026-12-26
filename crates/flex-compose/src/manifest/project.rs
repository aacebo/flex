use crate::{Manifest, Scope};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ProjectManifest {
    pub name: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub storage: Option<ProjectStorageLocation>,

    #[serde(flatten)]
    pub properties: Manifest,
}

impl ProjectManifest {
    pub fn scope(&self) -> std::sync::Arc<Scope> {
        let value = minijinja::context! {
            name => &self.name,
            version => &self.version,
            resources => minijinja::Value::from(minijinja::value::Serde(&self.properties.resources))
        };

        Scope::new(value).into()
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectStorageLocation {
    Local,

    #[serde(untagged)]
    Custom(std::path::PathBuf),
}

impl std::fmt::Display for ProjectStorageLocation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Local => write!(f, "local"),
            Self::Custom(path) => write!(f, "{}", path.display()),
        }
    }
}
