mod a365;
mod entra;
mod teams;

pub use a365::*;
pub use entra::*;
pub use teams::*;

use crate::Merge;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum Resource {
    A365(A365Resource),
    Entra(EntraResource),
    Teams(TeamsResource),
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
