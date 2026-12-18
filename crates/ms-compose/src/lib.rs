mod env;
mod manifest;
mod permissions;
mod project;
mod resources;
mod runtime;
mod var;

pub use env::*;
pub use manifest::*;
pub use permissions::*;
pub use project::*;
pub use resources::*;
pub use runtime::*;
pub use var::*;

pub trait Merge {
    fn merge(&mut self, other: Self) -> Result<(), Box<dyn std::error::Error>>;
}
