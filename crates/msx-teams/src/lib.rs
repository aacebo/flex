mod resource;

pub use resource::*;

use msx_core::Extension;

pub struct TeamsExtension;

impl Extension for TeamsExtension {
    fn name(&self) -> &'static str {
        "teams"
    }

    fn display_name(&self) -> &'static str {
        "Microsoft: Teams"
    }

    fn description(&self) -> &'static str {
        "Microsoft’s collaboration platform."
    }
}
