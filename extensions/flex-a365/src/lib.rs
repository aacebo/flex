mod auth;
mod client;
mod resource;

pub use client::*;
pub use resource::*;

use flex_core::{Context, CoreError, Extension, Resource, ResourceExtension, ResourceManifest};

pub struct A365Extension;

impl Extension for A365Extension {
    fn name(&self) -> &'static str {
        "a365"
    }

    fn display_name(&self) -> &'static str {
        "Microsoft: Agent 365"
    }

    fn description(&self) -> &'static str {
        "Microsoft’s platform for managing and governing AI agents."
    }

    fn as_resource(&self) -> Option<&dyn ResourceExtension> {
        Some(self)
    }
}

#[async_trait::async_trait]
impl ResourceExtension for A365Extension {
    async fn up(&self, _context: &Context, _manifest: ResourceManifest) -> Result<Resource, CoreError> {
        todo!()
    }

    async fn down(&self, _context: &Context, _resource: Resource) -> Result<(), CoreError> {
        todo!()
    }
}
