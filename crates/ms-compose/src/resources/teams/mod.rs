mod application;
mod bot;

pub use application::*;
pub use bot::*;

use crate::{Compile, Merge};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type")]
pub enum TeamsResource {
    #[serde(rename = "teams/application")]
    Application(TeamsApplication),

    #[serde(rename = "teams/bot")]
    Bot(TeamsBot),
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type")]
pub enum CompiledTeamsResource {
    #[serde(rename = "teams/application")]
    Application(CompiledTeamsApplication),

    #[serde(rename = "teams/bot")]
    Bot(CompiledTeamsBot),
}

impl Merge for TeamsResource {
    fn merge(&mut self, other: Self) -> Result<(), Box<dyn std::error::Error>> {
        match (self, other) {
            (Self::Application(a), Self::Application(b)) => a.merge(b),
            (Self::Bot(a), Self::Bot(b)) => a.merge(b),
            (a, b) => {
                *a = b;
                Ok(())
            }
        }
    }
}

impl Compile for TeamsResource {
    type Out = CompiledTeamsResource;

    fn compile(self, scope: std::sync::Arc<crate::Scope>) -> Result<Self::Out, Box<dyn std::error::Error>> {
        match self {
            Self::Application(value) => Ok(Self::Out::Application(value.compile(scope)?)),
            Self::Bot(value) => Ok(Self::Out::Bot(value.compile(scope)?)),
        }
    }
}
