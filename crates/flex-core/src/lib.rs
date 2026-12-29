mod account;
mod client;
mod context;
mod error;
pub mod inject;
mod resource;

pub use account::*;
pub use client::*;
pub use context::*;
pub use error::*;
pub use resource::*;

pub trait Extension: std::any::Any + Send + Sync {
    fn name(&self) -> &'static str;
    fn display_name(&self) -> &'static str;
    fn description(&self) -> &'static str;
    fn permissions(&self) -> flex_identity::PermissionSet {
        Default::default()
    }

    fn as_resource(&self) -> Option<&dyn ResourceExtension> {
        None
    }
}
