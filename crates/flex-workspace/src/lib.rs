mod resource;
pub mod types;

pub use resource::*;

pub async fn connect(
    path: impl Into<std::path::PathBuf>,
    project_id: uuid::Uuid,
) -> Result<WorkspaceStorage, Box<dyn std::error::Error>> {
    let path = path.into();

    if !path.exists() {
        std::fs::create_dir_all(&path)?;
    }

    let pool = sqlx::sqlite::SqlitePoolOptions::new()
        .connect_with(
            sqlx::sqlite::SqliteConnectOptions::new()
                .filename(path.join("projects").join(format!("{}.db", project_id.simple())))
                .create_if_missing(true),
        )
        .await?;

    sqlx::migrate!("./migrations").run(&pool).await?;
    Ok(WorkspaceStorage::new(pool.into()))
}

#[derive(Clone)]
pub struct WorkspaceStorage {
    _resources: ResourceStorage,
}

impl WorkspaceStorage {
    pub fn new(pool: std::sync::Arc<sqlx::SqlitePool>) -> Self {
        Self {
            _resources: ResourceStorage::new(pool.clone()),
        }
    }

    pub fn resources(&self) -> &ResourceStorage {
        &self._resources
    }
}
