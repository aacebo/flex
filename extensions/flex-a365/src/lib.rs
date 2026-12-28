mod client;
mod resource;

pub use client::*;
pub use resource::*;

use flex_core::{Context, CoreError, Extension, Permissions, ResourceExtension, ResourceRequest, ResourceResponse};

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

    fn permissions(&self) -> Permissions {
        Permissions::new()
            .user("ea9ffc3e-8a23-4a7d-836d-234d7c7565c1", Vec::<String>::new())
            .user(
                "https://graph.microsoft.com",
                ["AgentRegistration.Read.All", "AgentRegistration.ReadWrite.All"],
            )
    }

    fn as_resource(&self) -> Option<&dyn ResourceExtension> {
        Some(self)
    }
}

#[async_trait::async_trait]
impl ResourceExtension for A365Extension {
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
