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
