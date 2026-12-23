#[cfg(feature = "azure")]
pub mod azure;
mod error;
pub mod token;

pub use error::*;
