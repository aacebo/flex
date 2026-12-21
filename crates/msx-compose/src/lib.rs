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

use serde::de::Error;

use msx_core::{Connections, Context, Extension, Resource, Scope, Tenant};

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

    let data = tokio::fs::read_to_string(&path).await?;
    let mut manifest: ProjectManifest = serde_yaml::from_str(&data)?;

    for pattern in manifest.properties.include.clone() {
        for path in glob::glob(&pattern)? {
            let path = path?;
            let data = tokio::fs::read(&path).await?;
            let other: Manifest = serde_yaml::from_slice(&data)?;
            manifest.properties.merge(other)?;
        }
    }

    let scope = manifest.scope();
    let storage = std::sync::Arc::new(Storage::new(pool.into()));
    let connections = Default::default();
    let extensions = Default::default();
    let project = storage.projects().get_by_path(&path).await?;
    let project = if let Some(v) = project {
        let serde_json::Value::Object(properties) = serde_json::to_value(&manifest.properties)? else {
            return Err(ComposeError::Json(serde_json::error::Error::custom(
                "expected project properties to be an Object",
            ))
            .into());
        };

        storage
            .projects()
            .update(ProjectRecord {
                id: v.id,
                path: path.display().to_string(),
                name: manifest.name.clone(),
                version: manifest.version.clone().unwrap_or(v.version),
                properties,
                created_at: time::OffsetDateTime::now_utc(),
                updated_at: time::OffsetDateTime::now_utc(),
            })
            .await?
    } else {
        let serde_json::Value::Object(properties) = serde_json::to_value(&manifest.properties)? else {
            return Err(ComposeError::Json(serde_json::error::Error::custom(
                "expected project properties to be an Object",
            ))
            .into());
        };

        storage
            .projects()
            .create(ProjectRecord {
                id: uuid::Uuid::new_v4(),
                path: path.display().to_string(),
                name: manifest.name.clone(),
                version: manifest.version.clone().unwrap_or("0.0.0".to_string()),
                properties,
                created_at: time::OffsetDateTime::now_utc(),
                updated_at: time::OffsetDateTime::now_utc(),
            })
            .await?
    };

    Ok(Project {
        path,
        manifest,
        project,
        scope,
        storage,
        connections,
        extensions,
    })
}

#[allow(unused)]
pub struct Project {
    path: std::path::PathBuf,
    manifest: ProjectManifest,
    project: ProjectRecord,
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

    pub async fn up(&self) -> Result<(), ComposeError> {
        let mut context = Context::builder(&self.manifest.name);

        if let Some(version) = &self.manifest.version {
            context = context.version(version);
        }

        let context = context.build();

        for (name, manifest) in &self.manifest.properties.resources {
            let Some(extension) = self.extensions.get(&manifest.kind.extension) else {
                return Err(ExtensionError::not_found(&manifest.kind.extension).into());
            };

            let Some(resource_extension) = extension.as_resource() else {
                return Err(ExtensionError::incompatible(name, "resource").into());
            };

            let resource = resource_extension.up(&context, manifest.clone()).await?;
            let tenant = if let Some(existing) = self.storage.tenants().get_by_id(resource.tenant.id.parse()?).await? {
                self.storage
                    .tenants()
                    .update(TenantRecord {
                        id: existing.id,
                        kind: resource.tenant.kind.to_string(),
                        name: resource.tenant.name,
                        domain: resource.tenant.domain,
                        properties: resource.tenant.properties,
                        created_at: existing.created_at,
                        updated_at: time::OffsetDateTime::now_utc(),
                    })
                    .await?
            } else {
                self.storage
                    .tenants()
                    .create(TenantRecord {
                        id: resource.tenant.id.parse()?,
                        kind: resource.tenant.kind.to_string(),
                        name: resource.tenant.name,
                        domain: resource.tenant.domain,
                        properties: resource.tenant.properties,
                        created_at: time::OffsetDateTime::now_utc(),
                        updated_at: time::OffsetDateTime::now_utc(),
                    })
                    .await?
            };

            if let Some(existing) = self.storage.resources().get_by_name(self.project.id, name).await? {
                self.storage
                    .resources()
                    .update(ResourceRecord {
                        id: existing.id,
                        tenant_id: tenant.id,
                        project_id: existing.project_id,
                        source: manifest.kind.extension.clone(),
                        kind: resource.kind.to_string(),
                        name: resource.name,
                        properties: resource.properties.clone(),
                        created_at: existing.created_at,
                        updated_at: time::OffsetDateTime::now_utc(),
                    })
                    .await?;
            } else {
                self.storage
                    .resources()
                    .create(ResourceRecord {
                        id: uuid::Uuid::new_v4(),
                        tenant_id: tenant.id,
                        project_id: self.project.id,
                        source: manifest.kind.extension.clone(),
                        kind: resource.kind.to_string(),
                        name: resource.name,
                        properties: resource.properties.clone(),
                        created_at: time::OffsetDateTime::now_utc(),
                        updated_at: time::OffsetDateTime::now_utc(),
                    })
                    .await?;
            }
        }

        Ok(())
    }

    pub async fn down(&self) -> Result<(), ComposeError> {
        let mut context = Context::builder(&self.manifest.name);

        if let Some(version) = &self.manifest.version {
            context = context.version(version);
        }

        let context = context.build();

        for (name, manifest) in &self.manifest.properties.resources {
            let Some(extension) = self.extensions.get(&manifest.kind.extension) else {
                return Err(ExtensionError::not_found(&manifest.kind.extension).into());
            };

            let Some(resource_extension) = extension.as_resource() else {
                return Err(ExtensionError::incompatible(name, "resource").into());
            };

            let Some(resource) = self.storage.resources().get_by_name(self.project.id, name).await? else {
                return Err(ResourceError::not_found(name).into());
            };

            let Some(tenant) = self.storage.tenants().get_by_id(resource.tenant_id).await? else {
                return Err(ResourceError::tenant_not_found(name, resource.tenant_id).into());
            };

            resource_extension
                .down(
                    &context,
                    Resource {
                        id: resource.id.to_string(),
                        tenant: Tenant {
                            id: tenant.id.to_string(),
                            kind: tenant.kind.parse()?,
                            name: tenant.name,
                            domain: tenant.domain,
                            properties: tenant.properties,
                        },
                        kind: resource.kind.parse()?,
                        name: resource.name.clone(),
                        properties: resource.properties.clone(),
                    },
                )
                .await?;
        }

        Ok(())
    }
}
