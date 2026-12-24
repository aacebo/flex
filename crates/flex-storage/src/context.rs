use flex_core::Context;

use crate::Storage;

#[async_trait::async_trait]
pub trait StorageContext {
    async fn storage(&self) -> Option<std::sync::Arc<Storage>>;
    async fn try_storage(&self) -> Result<std::sync::Arc<Storage>, Box<dyn std::error::Error>>;
    fn with_storage(&self, storage: Storage) -> Context;
}

#[async_trait::async_trait]
impl StorageContext for Context {
    async fn storage(&self) -> Option<std::sync::Arc<Storage>> {
        self.get().await
    }

    async fn try_storage(&self) -> Result<std::sync::Arc<Storage>, Box<dyn std::error::Error>> {
        self.try_get().await
    }

    fn with_storage(&self, storage: Storage) -> Context {
        self.clone().with(storage)
    }
}
