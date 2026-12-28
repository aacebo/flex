mod client;
mod permissions;
mod resource;

pub use client::*;
pub use permissions::*;
pub use resource::*;

use flex_core::{Context, CoreError, Extension, ResourceExtension, ResourceRequest, ResourceResponse};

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
