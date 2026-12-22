mod agent_identity;
mod agent_identity_blueprint;
mod agent_user;
mod application;

pub use agent_identity::*;
pub use agent_identity_blueprint::*;
pub use agent_user::*;
pub use application::*;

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
