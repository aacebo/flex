pub use flex_system::*;

use flex_core::Context;

#[async_trait::async_trait]
pub trait SystemStorageContext {
    async fn system_storage(&self) -> Option<std::sync::Arc<SystemStorage>>;
    async fn try_system_storage(&self) -> Result<std::sync::Arc<SystemStorage>, Box<dyn std::error::Error>>;
    fn with_system_storage(&self, storage: SystemStorage) -> Context;
}

#[async_trait::async_trait]
impl SystemStorageContext for Context {
    async fn system_storage(&self) -> Option<std::sync::Arc<SystemStorage>> {
        self.get().await
    }

    async fn try_system_storage(&self) -> Result<std::sync::Arc<SystemStorage>, Box<dyn std::error::Error>> {
        self.try_get().await
    }

    fn with_system_storage(&self, storage: SystemStorage) -> Context {
        self.clone().with(storage)
    }
}
