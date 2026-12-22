use msx_system::SystemStorage;
use msx_workspace::WorkspaceStorage;

#[derive(Clone)]
pub struct Storage {
    _system: SystemStorage,
    _workspace: WorkspaceStorage,
}

impl Storage {
    pub async fn connect(
        path: impl Into<std::path::PathBuf>,
        project_id: uuid::Uuid,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let path = path.into();

        Ok(Self {
            _system: msx_system::connect(&path).await?,
            _workspace: msx_workspace::connect(&path, project_id).await?,
        })
    }

    pub fn system(&self) -> &SystemStorage {
        &self._system
    }

    pub fn workspace(&self) -> &WorkspaceStorage {
        &self._workspace
    }
}
