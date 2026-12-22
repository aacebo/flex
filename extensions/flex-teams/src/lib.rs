mod auth;
mod client;
mod resource;

pub use client::*;
pub use resource::*;

use flex_core::{Context, CoreError, Extension, Resource, ResourceExtension, ResourceManifest};

pub struct TeamsExtension;

impl Extension for TeamsExtension {
    fn name(&self) -> &'static str {
        "teams"
    }

    fn display_name(&self) -> &'static str {
        "Microsoft: Teams"
    }

    fn description(&self) -> &'static str {
        "Microsoft’s collaboration platform."
    }

    fn as_resource(&self) -> Option<&dyn ResourceExtension> {
        Some(self)
    }
}

#[async_trait::async_trait]
impl ResourceExtension for TeamsExtension {
    async fn up(&self, _context: &Context, _manifest: ResourceManifest) -> Result<Resource, CoreError> {
        todo!()
    }

    async fn down(&self, _context: &Context, _resource: Resource) -> Result<(), CoreError> {
        todo!()
    }
}
