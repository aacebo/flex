mod down;
mod up;

use flex_core::Extension;

use crate::{ComposeError, Manifest, Merge, ProjectManifest};

pub struct Workspace {
    #[allow(unused)]
    path: std::path::PathBuf,
    manifest: ProjectManifest,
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
        return Err(ComposeError::NotFound("User home directory".into()).into());
    };

    let dir: std::path::PathBuf = format!("{}/.flex", homedir.display()).parse()?;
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

    if !tokio::fs::try_exists(dir.join("projects")).await.unwrap_or_default() {
        tokio::fs::create_dir(dir.join("projects")).await?;
    }

    let extensions = Default::default();

    Ok(Workspace {
        path,
        manifest,
        extensions,
    })
}
