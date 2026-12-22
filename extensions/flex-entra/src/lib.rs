mod auth;
mod client;
mod permissions;
mod resource;

pub use client::*;
pub use permissions::*;
pub use resource::*;

use flex_core::{Context, CoreError, Extension, Resource, ResourceExtension, ResourceManifest};

pub struct EntraExtension;

impl Extension for EntraExtension {
    fn name(&self) -> &'static str {
        "entra"
    }

    fn display_name(&self) -> &'static str {
        "Microsoft: Entra"
    }

    fn description(&self) -> &'static str {
        "Microsoft’s identity and access product family."
    }

    fn as_resource(&self) -> Option<&dyn ResourceExtension> {
        Some(self)
    }
}

#[async_trait::async_trait]
impl ResourceExtension for EntraExtension {
    async fn up(&self, _context: &Context, _manifest: ResourceManifest) -> Result<Resource, CoreError> {
        todo!()
    }

    async fn down(&self, _context: &Context, _resource: Resource) -> Result<(), CoreError> {
        todo!()
    }
}
