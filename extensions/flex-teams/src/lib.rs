mod client;
mod resource;

pub use client::*;
pub use resource::*;

use flex_core::{Context, CoreError, Extension, ResourceExtension, ResourceRequest, ResourceResponse};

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
    async fn create(&self, _context: &Context, _req: ResourceRequest) -> Result<ResourceResponse, CoreError> {
        todo!()
    }

    async fn update(&self, _context: &Context, _id: &str, _req: ResourceRequest) -> Result<ResourceResponse, CoreError> {
        todo!()
    }

    async fn delete(&self, _context: &Context, _id: &str, _req: ResourceRequest) -> Result<(), CoreError> {
        todo!()
    }
}
