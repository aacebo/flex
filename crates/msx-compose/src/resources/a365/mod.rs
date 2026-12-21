mod agent_registration;
mod messaging_endpoint;

pub use agent_registration::*;
pub use messaging_endpoint::*;

use crate::Merge;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type")]
pub enum A365Resource {
    #[serde(rename = "a365/agent-registration")]
    AgentRegistration(A365AgentRegistration),

    #[serde(rename = "a365/messaging-endpoint")]
    MessagingEndpoint(A365MessagingEndpoint),
}

impl Merge for A365Resource {
    fn merge(&mut self, other: Self) -> Result<(), Box<dyn std::error::Error>> {
        match (self, other) {
            (Self::AgentRegistration(a), Self::AgentRegistration(b)) => a.merge(b),
            (Self::MessagingEndpoint(a), Self::MessagingEndpoint(b)) => a.merge(b),
            (a, b) => {
                *a = b;
                Ok(())
            }
        }
    }
}
