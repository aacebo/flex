mod agent_identity;
mod agent_identity_blueprint;
mod agent_user;
mod application;

pub use agent_identity::*;
pub use agent_identity_blueprint::*;
pub use agent_user::*;
pub use application::*;

use crate::{Compile, Merge};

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

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type")]
pub enum CompiledEntraResource {
    #[serde(rename = "entra/agent-identity")]
    AgentIdentity(CompiledEntraAgentIdentity),

    #[serde(rename = "entra/agent-identity-blueprint")]
    AgentIdentityBlueprint(CompiledEntraAgentIdentityBlueprint),

    #[serde(rename = "entra/agent-user")]
    AgentUser(CompiledEntraAgentUser),

    #[serde(rename = "entra/application")]
    Application(CompiledEntraApplication),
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

impl Compile for EntraResource {
    type Out = CompiledEntraResource;

    fn compile(self, scope: std::sync::Arc<crate::Scope>) -> Result<Self::Out, Box<dyn std::error::Error>> {
        match self {
            Self::AgentIdentity(value) => Ok(Self::Out::AgentIdentity(value.compile(scope)?)),
            Self::AgentIdentityBlueprint(value) => Ok(Self::Out::AgentIdentityBlueprint(value.compile(scope)?)),
            Self::AgentUser(value) => Ok(Self::Out::AgentUser(value.compile(scope)?)),
            Self::Application(value) => Ok(Self::Out::Application(value.compile(scope)?)),
        }
    }
}
