mod agent_registration;
mod messaging_endpoint;

pub use agent_registration::*;
pub use messaging_endpoint::*;

use crate::{Compile, Merge};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type")]
pub enum A365Resource {
    #[serde(rename = "a365/agent-registration")]
    AgentRegistration(A365AgentRegistration),

    #[serde(rename = "a365/messaging-endpoint")]
    MessagingEndpoint(A365MessagingEndpoint),
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type")]
pub enum CompiledA365Resource {
    #[serde(rename = "a365/agent-registration")]
    AgentRegistration(CompiledA365AgentRegistration),

    #[serde(rename = "a365/messaging-endpoint")]
    MessagingEndpoint(CompiledA365MessagingEndpoint),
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

impl Compile for A365Resource {
    type Out = CompiledA365Resource;

    fn compile(self, scope: std::sync::Arc<crate::Scope>) -> Result<Self::Out, Box<dyn std::error::Error>> {
        match self {
            Self::AgentRegistration(value) => Ok(Self::Out::AgentRegistration(value.compile(scope)?)),
            Self::MessagingEndpoint(value) => Ok(Self::Out::MessagingEndpoint(value.compile(scope)?)),
        }
    }
}
