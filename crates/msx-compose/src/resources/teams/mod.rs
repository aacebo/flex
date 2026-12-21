mod application;
mod bot;

pub use application::*;
pub use bot::*;

use crate::Merge;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type")]
pub enum TeamsResource {
    #[serde(rename = "teams/application")]
    Application(TeamsApplication),

    #[serde(rename = "teams/bot")]
    Bot(TeamsBot),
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
