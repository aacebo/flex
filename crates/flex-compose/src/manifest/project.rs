use flex_core::Context;

use crate::{Manifest, Render, Scope};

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
    pub fn scope(&self) -> Result<std::sync::Arc<Scope>, Box<dyn std::error::Error>> {
        Ok(Scope::from_map([
            ("name".into(), self.name.clone().into()),
            ("version".into(), self.version.clone().into()),
            ("resources".into(), serde_json::to_value(self.properties.resources.clone())?),
        ])
        .into())
    }
}

#[async_trait::async_trait]
impl Render for ProjectManifest {
    async fn render(&mut self, context: &Context) -> Result<(), Box<dyn std::error::Error>> {
        self.properties.render(context).await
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
