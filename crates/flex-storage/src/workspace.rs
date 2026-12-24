pub use flex_workspace::*;

use flex_core::Context;

#[async_trait::async_trait]
pub trait WorkspaceStorageContext {
    async fn workspace_storage(&self) -> Option<std::sync::Arc<WorkspaceStorage>>;
    async fn try_workspace_storage(&self) -> Result<std::sync::Arc<WorkspaceStorage>, Box<dyn std::error::Error>>;
    fn with_workspace_storage(&self, storage: WorkspaceStorage) -> Context;
}

#[async_trait::async_trait]
impl WorkspaceStorageContext for Context {
    async fn workspace_storage(&self) -> Option<std::sync::Arc<WorkspaceStorage>> {
        self.get().await
    }

    async fn try_workspace_storage(&self) -> Result<std::sync::Arc<WorkspaceStorage>, Box<dyn std::error::Error>> {
        self.try_get().await
    }

    fn with_workspace_storage(&self, storage: WorkspaceStorage) -> Context {
        self.clone().with(storage)
    }
}
