mod agent_registration;
mod messaging_endpoint;

pub use agent_registration::*;
pub use messaging_endpoint::*;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type")]
pub enum A365Resource {
    #[serde(rename = "a365/agent-registration")]
    AgentRegistration(A365AgentRegistration),

    #[serde(rename = "a365/messaging-endpoint")]
    MessagingEndpoint(A365MessagingEndpoint),
}
