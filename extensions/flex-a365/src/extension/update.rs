use flex_core::{Context, CoreError, ResourceRequest, ResourceResponse};

use crate::{A365Client, A365Resource};

use super::{A365Extension, registration};

impl A365Extension {
    pub(super) async fn update_resource(
        &self,
        context: &Context,
        id: &str,
        req: ResourceRequest,
    ) -> Result<ResourceResponse, CoreError> {
        let resource: A365Resource = serde_json::from_value(serde_json::to_value(&req)?)?;
        let client = A365Client::new(context).await?;

        match resource {
            A365Resource::AgentRegistration(input) => {
                let model = registration(context, &req.name, input, false).await?;
                client.update_registration(id, &model).await?;
            }
            A365Resource::MessagingEndpoint(input) => {
                if !input.blueprint.eq_ignore_ascii_case(id) {
                    return Err(CoreError::from_message(
                        "Agent 365 messaging endpoint blueprint cannot be changed",
                    ));
                }

                client.update_messaging_endpoint(id, &input.url).await?;
            }
        }

        Ok(ResourceResponse {
            id: id.into(),
            name: req.name,
            kind: req.kind,
            properties: req.properties,
        })
    }
}
