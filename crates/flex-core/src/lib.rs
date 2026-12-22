mod client;
mod context;
mod error;
mod resource;

pub use client::*;
pub use context::*;
pub use error::*;
pub use resource::*;

pub trait Extension: std::any::Any + Send + Sync {
    fn name(&self) -> &'static str;
    fn display_name(&self) -> &'static str;
    fn description(&self) -> &'static str;
    fn as_resource(&self) -> Option<&dyn ResourceExtension> {
        None
    }
}
