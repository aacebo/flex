mod agent_identity;
mod agent_identity_blueprint;
mod agent_user;
mod application;

pub use agent_identity::*;
pub use agent_identity_blueprint::*;
pub use agent_user::*;
pub use application::*;

use crate::Merge;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type")]
pub enum EntraResource {
    #[serde(rename = "entra/agent-identity")]
    AgentIdentity(EntraAgentIdentity),

    #[serde(rename = "entra/agent-identity-blueprint")]
    AgentIdentityBlueprint(EntraAgentIdentityBlueprint),

    #[serde(rename = "entra/agent-user")]
    AgentUser(EntraAgentUser),

    #[serde(rename = "entra/application")]
    Application(EntraApplication),
}

impl Merge for EntraResource {
    fn merge(&mut self, other: Self) -> Result<(), Box<dyn std::error::Error>> {
        match (self, other) {
            (Self::AgentIdentity(a), Self::AgentIdentity(b)) => a.merge(b),
            (Self::AgentIdentityBlueprint(a), Self::AgentIdentityBlueprint(b)) => a.merge(b),
            (Self::AgentUser(a), Self::AgentUser(b)) => a.merge(b),
            (Self::Application(a), Self::Application(b)) => a.merge(b),
            (a, b) => {
                *a = b;
                Ok(())
            }
        }
    }
}
