mod a365;
mod entra;
mod teams;

pub use a365::*;
pub use entra::*;
pub use teams::*;

use crate::{Compile, Merge};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum Resource {
    A365(A365Resource),
    Entra(EntraResource),
    Teams(TeamsResource),
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum CompiledResource {
    A365(CompiledA365Resource),
    Entra(CompiledEntraResource),
    Teams(CompiledTeamsResource),
}

impl Merge for Resource {
    fn merge(&mut self, other: Self) -> Result<(), Box<dyn std::error::Error>> {
        match (self, other) {
            (Self::A365(a), Self::A365(b)) => a.merge(b),
            (Self::Entra(a), Self::Entra(b)) => a.merge(b),
            (Self::Teams(a), Self::Teams(b)) => a.merge(b),
            (a, b) => {
                *a = b;
                Ok(())
            }
        }
    }
}

impl Compile for Resource {
    type Out = CompiledResource;

    fn compile(self, scope: std::sync::Arc<crate::Scope>) -> Result<Self::Out, Box<dyn std::error::Error>> {
        match self {
            Self::A365(value) => Ok(Self::Out::A365(value.compile(scope)?)),
            Self::Entra(value) => Ok(Self::Out::Entra(value.compile(scope)?)),
            Self::Teams(value) => Ok(Self::Out::Teams(value.compile(scope)?)),
        }
    }
}
