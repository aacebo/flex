mod connections;
mod context;
mod error;
mod resource;
mod scope;

pub use connections::*;
pub use context::*;
pub use error::*;
pub use resource::*;
pub use scope::*;

pub trait Extension: std::any::Any + Send + Sync {
    fn name(&self) -> &'static str;
    fn display_name(&self) -> &'static str;
    fn description(&self) -> &'static str;
}

pub trait Merge {
    fn merge(&mut self, other: Self) -> Result<(), CoreError>;
}
