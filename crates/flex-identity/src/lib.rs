mod application;
#[cfg(feature = "azure")]
pub mod azure;
mod error;
mod permissions;
pub mod token;

pub use application::*;
pub use error::*;
pub use permissions::*;

#[async_trait::async_trait]
pub trait ApiCredential: std::fmt::Debug + Send + Sync {
    async fn token(&self, scopes: &[&str]) -> Result<String, Box<dyn std::error::Error>>;
}
