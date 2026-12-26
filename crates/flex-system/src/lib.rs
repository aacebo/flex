mod account;
mod project;
mod setting;
mod tenant;
mod token;
pub mod types;

pub use account::*;
pub use project::*;
pub use setting::*;
pub use tenant::*;
pub use token::*;

pub async fn connect(path: impl Into<std::path::PathBuf>) -> Result<SystemStorage, Box<dyn std::error::Error>> {
    let path = path.into();

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let pool = sqlx::sqlite::SqlitePoolOptions::new()
        .connect_with(
            sqlx::sqlite::SqliteConnectOptions::new()
                .filename(path)
                .create_if_missing(true),
        )
        .await?;

    sqlx::migrate!("./migrations").run(&pool).await?;
    Ok(SystemStorage::new(pool.into()))
}

#[derive(Clone)]
pub struct SystemStorage {
    _accounts: AccountStorage,
    _tenants: TenantStorage,
    _projects: ProjectStorage,
    _tokens: TokenStorage,
    _settings: SettingStorage,
}

impl SystemStorage {
    pub fn new(pool: std::sync::Arc<sqlx::SqlitePool>) -> Self {
        Self {
            _accounts: AccountStorage::new(pool.clone()),
            _tenants: TenantStorage::new(pool.clone()),
            _projects: ProjectStorage::new(pool.clone()),
            _tokens: TokenStorage::new(pool.clone()),
            _settings: SettingStorage::new(pool),
        }
    }

    pub fn accounts(&self) -> &AccountStorage {
        &self._accounts
    }

    pub fn tenants(&self) -> &TenantStorage {
        &self._tenants
    }

    pub fn projects(&self) -> &ProjectStorage {
        &self._projects
    }

    pub fn tokens(&self) -> &TokenStorage {
        &self._tokens
    }

    pub fn settings(&self) -> &SettingStorage {
        &self._settings
    }
}
