mod a365;
mod entra;
mod teams;

pub use a365::*;
pub use entra::*;
pub use teams::*;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum Resource {
    A365(A365Resource),
    Entra(EntraResource),
    Teams(TeamsResource),
}
