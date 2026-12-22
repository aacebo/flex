mod project;
mod tenant;
pub mod types;

pub use project::*;
pub use tenant::*;

pub async fn connect(path: impl Into<std::path::PathBuf>) -> Result<SystemStorage, sqlx::migrate::MigrateError> {
    let path = path.into();
    let pool = sqlx::sqlite::SqlitePoolOptions::new()
        .connect_with(
            sqlx::sqlite::SqliteConnectOptions::new()
                .filename(path.join("system.db"))
                .create_if_missing(true),
        )
        .await?;

    sqlx::migrate!("./migrations").run(&pool).await?;
    Ok(SystemStorage::new(pool.into()))
}

#[derive(Clone)]
pub struct SystemStorage {
    _tenants: TenantStorage,
    _projects: ProjectStorage,
}

impl SystemStorage {
    pub fn new(pool: std::sync::Arc<sqlx::SqlitePool>) -> Self {
        Self {
            _tenants: TenantStorage::new(pool.clone()),
            _projects: ProjectStorage::new(pool.clone()),
        }
    }

    pub fn tenants(&self) -> &TenantStorage {
        &self._tenants
    }

    pub fn projects(&self) -> &ProjectStorage {
        &self._projects
    }
}
