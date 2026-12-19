use msx_core::Extension;

pub struct A365Extension;

impl Extension for A365Extension {
    fn name(&self) -> &'static str {
        "a365"
    }

    fn display_name(&self) -> &'static str {
        "Microsoft: Agent 365"
    }

    fn description(&self) -> &'static str {
        "Microsoft’s platform for managing and governing AI agents."
    }
}
