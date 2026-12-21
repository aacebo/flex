mod env;
mod manifest;
mod merge;
mod permissions;
mod project;
mod var;

pub use env::*;
pub use manifest::*;
pub use merge::*;
pub use permissions::*;
pub use project::*;
pub use var::*;

use msx_core::{Connections, CoreError, Extension, Scope};

pub async fn load(path: std::path::PathBuf) -> Result<Project, Box<dyn std::error::Error>> {
    let data = tokio::fs::read_to_string(path).await?;
    let mut project: ProjectManifest = serde_yaml::from_str(&data)?;

    for pattern in project.manifest.include.clone() {
        for path in glob::glob(&pattern)? {
            let path = path?;
            let data = tokio::fs::read(&path).await?;
            let manifest: Manifest = serde_yaml::from_slice(&data)?;
            project.manifest.merge(manifest)?;
        }
    }

    let scope = project.scope();
    let connections = Default::default();
    let extensions = Default::default();

    Ok(Project {
        manifest: project,
        scope,
        connections,
        extensions,
    })
}

pub struct Project {
    manifest: ProjectManifest,
    scope: std::sync::Arc<Scope>,
    connections: std::sync::Arc<Connections>,
    extensions: std::collections::BTreeMap<String, std::sync::Arc<dyn Extension>>,
}

impl Project {
    pub fn with(mut self, extension: impl Extension) -> Self {
        self.extensions
            .insert(extension.name().to_string(), std::sync::Arc::new(extension));
        self
    }

    pub fn manifest(&self) -> &ProjectManifest {
        &self.manifest
    }

    pub fn connections(&self) -> &Connections {
        &self.connections
    }

    pub fn extensions(&self) -> impl Iterator<Item = &dyn Extension> {
        self.extensions.values().map(|v| v.as_ref())
    }

    pub async fn up(&self) -> Result<(), CoreError> {
        todo!()
    }

    pub async fn down(&self) -> Result<(), CoreError> {
        todo!()
    }
}
