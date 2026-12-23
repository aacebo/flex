mod down;
mod up;

use flex_core::Extension;
use flex_storage::Storage;

use crate::{ComposeError, Manifest, Merge, ProjectManifest};

pub struct Workspace {
    #[allow(unused)]
    path: std::path::PathBuf,
    manifest: ProjectManifest,
    storage: std::sync::Arc<Storage>,
    extensions: std::collections::BTreeMap<String, std::sync::Arc<dyn Extension>>,
}

impl Workspace {
    pub fn with(mut self, extension: impl Extension) -> Self {
        self.extensions
            .insert(extension.name().to_string(), std::sync::Arc::new(extension));
        self
    }
}

pub async fn load(path: std::path::PathBuf) -> Result<Workspace, Box<dyn std::error::Error>> {
    let path = std::path::absolute(&path)?;

    let Some(homedir) = dirs::home_dir() else {
        return Err(ComposeError::NotFound(format!("User home directory")).into());
    };

    let dir: std::path::PathBuf = format!("{}/.flex", homedir.display()).parse()?;

    if !tokio::fs::try_exists(&dir).await.unwrap_or_default() {
        tokio::fs::create_dir(&dir).await?;
    }

    let data = tokio::fs::read(&path).await?;
    let mut manifest: ProjectManifest = serde_yaml::from_slice(&data)?;

    for pattern in manifest.properties.include.clone() {
        for path in glob::glob(&pattern)? {
            let path = path?;
            let data = tokio::fs::read(&path).await?;
            let other: Manifest = serde_yaml::from_slice(&data)?;
            manifest.properties.merge(other)?;
        }
    }

    let system = flex_system::connect(&dir).await?;
    let project = if let Some(v) = system.projects().get_by_path(&path).await? {
        system
            .projects()
            .update(
                v.id,
                flex_system::ProjectUpdate {
                    name: Some(&manifest.name),
                    version: manifest.version.as_deref(),
                    ..Default::default()
                },
            )
            .await?
    } else {
        system
            .projects()
            .create(flex_system::ProjectCreate {
                path: &path.display().to_string(),
                name: &manifest.name,
                version: manifest.version.as_deref(),
                properties: None,
            })
            .await?
    };

    if !tokio::fs::try_exists(dir.join("projects")).await.unwrap_or_default() {
        tokio::fs::create_dir(dir.join("projects")).await?;
    }

    let extensions = Default::default();
    let storage = flex_storage::connect(&dir, project.id).await?.into();

    Ok(Workspace {
        path,
        manifest,
        storage,
        extensions,
    })
}
