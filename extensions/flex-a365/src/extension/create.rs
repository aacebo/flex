use flex_core::{Context, CoreError, ResourceRequest, ResourceResponse};

use crate::{A365Client, A365Resource, MessagingEndpoint};

use super::{A365Extension, registration};

impl A365Extension {
    pub(super) async fn create_resource(&self, context: &Context, req: ResourceRequest) -> Result<ResourceResponse, CoreError> {
        let resource: A365Resource = serde_json::from_value(serde_json::to_value(&req)?)?;
        let client = A365Client::new(context).await?;
        let id = match resource {
            A365Resource::AgentRegistration(input) => {
                let model = registration(context, &req.name, input, true).await?;
                let result = client.create_registration(&model).await?;

                result
                    .id
                    .ok_or_else(|| CoreError::from_message("Agent registration response is missing `id`"))?
            }
            A365Resource::MessagingEndpoint(input) => {
                let account = flex_core::AccountContext::try_account(context).await?;
                let model = MessagingEndpoint {
                    agent_identity_blueprint_id: input.blueprint.clone(),
                    callback_uri: input.url,
                    tenant_id: account.tenant_id.clone(),
                };
                client.create_messaging_endpoint(&model).await?;
                input.blueprint
            }
        };

        Ok(ResourceResponse {
            id,
            name: req.name,
            kind: req.kind,
            properties: req.properties,
        })
    }
}
