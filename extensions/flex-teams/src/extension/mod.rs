mod create;
mod delete;
mod update;

use flex_core::{Context, CoreError, Extension, ResourceExtension, ResourceRequest, ResourceResponse};
use flex_identity::{Permissions, azure};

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

    fn permissions(&self) -> Permissions {
        Permissions::new()
            .user(azure::GRAPH.uri, ["AppCatalog.ReadWrite.All"])
            .user(azure::TEAMS_DEVELOPER_PORTAL.uri, ["AppDefinitions.ReadWrite"])
    }

    fn as_resource(&self) -> Option<&dyn ResourceExtension> {
        Some(self)
    }
}

#[async_trait::async_trait]
impl ResourceExtension for TeamsExtension {
    async fn create(&self, context: &Context, req: ResourceRequest) -> Result<ResourceResponse, CoreError> {
        self.create_resource(context, req).await
    }

    async fn update(&self, context: &Context, id: &str, req: ResourceRequest) -> Result<ResourceResponse, CoreError> {
        self.update_resource(context, id, req).await
    }

    async fn delete(&self, context: &Context, id: &str, req: ResourceRequest) -> Result<(), CoreError> {
        self.delete_resource(context, id, req).await
    }
}
