mod auth;
mod client;
mod permissions;
mod resource;

pub use client::*;
pub use permissions::*;
pub use resource::*;

use msx_core::Extension;

pub struct EntraExtension;

impl Extension for EntraExtension {
    fn name(&self) -> &'static str {
        "entra"
    }

    fn display_name(&self) -> &'static str {
        "Microsoft: Entra"
    }

    fn description(&self) -> &'static str {
        "Microsoft’s identity and access product family."
    }
}
