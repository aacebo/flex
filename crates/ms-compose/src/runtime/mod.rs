mod error;

pub use error::*;

use crate::{Manifest, Merge, Project};

pub struct Runtime {
    project: Project,
}

impl Runtime {
    pub async fn load(path: std::path::PathBuf) -> Result<Self, Box<dyn std::error::Error>> {
        if !tokio::fs::try_exists(&path).await.unwrap_or_default() {
            return Err(RuntimeError::FileNotFound(path.clone()).boxed());
        }

        let data = tokio::fs::read(path).await?;
        let mut project: Project = serde_yaml::from_slice(&data)?;

        for pattern in project.manifest.include.clone() {
            for path in glob::glob(&pattern)? {
                let path = path?;

                if !tokio::fs::try_exists(&path).await.unwrap_or_default() {
                    return Err(RuntimeError::FileNotFound(path.clone()).boxed());
                }

                let data = tokio::fs::read(&path).await?;
                let manifest: Manifest = serde_yaml::from_slice(&data)?;
                project.manifest.merge(manifest).map_err(RuntimeError::Other)?;
            }
        }

        Ok(Self { project })
    }
}

impl Runtime {
    pub fn project(&self) -> &Project {
        &self.project
    }
}
