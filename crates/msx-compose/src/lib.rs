mod env;
mod error;
mod manifest;
mod merge;
mod permissions;
mod storage;
mod var;

pub use env::*;
pub use error::*;
pub use manifest::*;
pub use merge::*;
pub use permissions::*;
pub use storage::*;
pub use var::*;

use msx_core::{Connections, CoreError, Extension, Scope};

pub async fn load(path: std::path::PathBuf) -> Result<Project, Box<dyn std::error::Error>> {
    let Some(homedir) = dirs::home_dir() else {
        return Err(ComposeError::DirectoryNotFound("~/".to_string()).into());
    };

    let dir = format!("{}/.msx", homedir.display());

    if !tokio::fs::try_exists(&dir).await.unwrap_or_default() {
        tokio::fs::create_dir(&dir).await?;
    }

    let pool = sqlx::sqlite::SqlitePoolOptions::new()
        .connect_with(
            sqlx::sqlite::SqliteConnectOptions::new()
                .filename(format!("{dir}/global.db"))
                .create_if_missing(true),
        )
        .await?;

    sqlx::migrate!("./migrations").run(&pool).await?;

    let data = tokio::fs::read_to_string(path).await?;
    let mut project: ProjectManifest = serde_yaml::from_str(&data)?;

    for pattern in project.properties.include.clone() {
        for path in glob::glob(&pattern)? {
            let path = path?;
            let data = tokio::fs::read(&path).await?;
            let manifest: Manifest = serde_yaml::from_slice(&data)?;
            project.properties.merge(manifest)?;
        }
    }

    let scope = project.scope();
    let storage = Storage::new(pool.into()).into();
    let connections = Default::default();
    let extensions = Default::default();

    Ok(Project {
        manifest: project,
        scope,
        storage,
        connections,
        extensions,
    })
}

#[allow(unused)]
pub struct Project {
    manifest: ProjectManifest,
    scope: std::sync::Arc<Scope>,
    storage: std::sync::Arc<Storage>,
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
