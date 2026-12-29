mod assert;
mod credential;

pub use assert::*;
pub use credential::*;

use crate::Application;

pub const GRAPH: Application = Application {
    id: "00000003-0000-0000-c000-000000000000",
    name: "Microsoft Graph",
    uri: "https://graph.microsoft.com",
};

pub const AZURE_RESOURCE_MANAGER: Application = Application {
    id: "797f4846-ba00-4fd7-ba43-dac1f8f63013",
    name: "Azure Resource Manager",
    uri: "https://management.azure.com",
};

pub const A365_TOOLING_GATEWAY: Application = Application {
    id: "ea9ffc3e-8a23-4a7d-836d-234d7c7565c1",
    name: "A365 Agent Tooling Gateway",
    uri: "https://agent365.svc.cloud.microsoft",
};

pub const TEAMS_DEVELOPER_PORTAL: Application = Application {
    id: "e1979c22-8b73-4aed-a4da-572cc4d0b832",
    name: "Teams Developer Portal",
    uri: "https://dev.teams.microsoft.com",
};
