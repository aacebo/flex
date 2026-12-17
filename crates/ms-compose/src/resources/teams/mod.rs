mod application;
mod bot;

pub use application::*;
pub use bot::*;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type")]
pub enum TeamsResource {
    #[serde(rename = "teams/application")]
    Application(TeamsApplication),

    #[serde(rename = "teams/bot")]
    Bot(TeamsBot),
}
