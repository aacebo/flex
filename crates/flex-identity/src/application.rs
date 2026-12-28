#[derive(Debug, Clone, Eq, PartialEq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub struct Application {
    /// ex. `00000003-0000-0000-c000-000000000000`
    pub id: &'static str,

    /// ex. `Microsoft Graph`
    pub name: &'static str,

    /// ex. `https://graph.microsoft.com`
    pub uri: &'static str,
}
