mod context;
pub mod types;

pub use context::*;

use flex_system::SystemStorage;
use flex_workspace::WorkspaceStorage;

pub async fn connect(path: impl Into<std::path::PathBuf>, project_id: uuid::Uuid) -> Result<Storage, Box<dyn std::error::Error>> {
    let path = path.into();

    Ok(Storage {
        _system: flex_system::connect(&path).await?,
        _workspace: flex_workspace::connect(&path, project_id).await?,
    })
}

#[derive(Clone)]
pub struct Storage {
    _system: SystemStorage,
    _workspace: WorkspaceStorage,
}

impl Storage {
    pub fn system(&self) -> &SystemStorage {
        &self._system
    }

    pub fn workspace(&self) -> &WorkspaceStorage {
        &self._workspace
    }
}
