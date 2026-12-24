#[cfg(feature = "system")]
pub mod system;
#[cfg(feature = "workspace")]
pub mod workspace;

#[cfg(feature = "system")]
pub use flex_system::SystemStorage;
#[cfg(feature = "workspace")]
pub use flex_workspace::WorkspaceStorage;
