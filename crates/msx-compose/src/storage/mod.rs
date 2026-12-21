mod extension;
mod log;
mod project;
mod resource;
mod task;
mod tenant;

pub use extension::*;
pub use log::*;
pub use project::*;
pub use resource::*;
pub use task::*;
pub use tenant::*;

#[derive(Clone)]
pub struct Storage {
    _tenants: TenantStorage,
    _projects: ProjectStorage,
    _resources: ResourceStorage,
    _logs: LogStorage,
    _tasks: TaskStorage,
    _extensions: ExtensionStorage,
}

impl Storage {
    pub fn new(pool: std::sync::Arc<sqlx::SqlitePool>) -> Self {
        Self {
            _tenants: TenantStorage::new(pool.clone()),
            _projects: ProjectStorage::new(pool.clone()),
            _resources: ResourceStorage::new(pool.clone()),
            _logs: LogStorage::new(pool.clone()),
            _tasks: TaskStorage::new(pool.clone()),
            _extensions: ExtensionStorage::new(pool),
        }
    }

    pub fn tenants(&self) -> &TenantStorage {
        &self._tenants
    }

    pub fn projects(&self) -> &ProjectStorage {
        &self._projects
    }

    pub fn resources(&self) -> &ResourceStorage {
        &self._resources
    }

    pub fn logs(&self) -> &LogStorage {
        &self._logs
    }

    pub fn tasks(&self) -> &TaskStorage {
        &self._tasks
    }

    pub fn extensions(&self) -> &ExtensionStorage {
        &self._extensions
    }
}
