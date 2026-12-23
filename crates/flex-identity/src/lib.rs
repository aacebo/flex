#[cfg(feature = "azure")]
pub mod azure;
mod error;
pub mod token;

pub use error::*;

#[async_trait::async_trait]
pub trait ApiCredential: std::fmt::Debug + Send + Sync {
    async fn token(&self, scopes: &[&str]) -> Result<String, Box<dyn std::error::Error>>;
}
