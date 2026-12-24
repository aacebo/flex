#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0} not found.")]
    NotFound(String),

    #[error("Unauthorized: {0}")]
    UnAuthorized(String),

    #[error(transparent)]
    IO(#[from] std::io::Error),

    #[error(transparent)]
    Cli(#[from] clap::Error),

    #[error(transparent)]
    Uuid(#[from] uuid::Error),

    #[error(transparent)]
    Azure(#[from] azure_core::Error),

    #[error(transparent)]
    Database(Box<dyn std::error::Error>),

    #[error(transparent)]
    Compose(Box<dyn std::error::Error>),

    #[error(transparent)]
    Identity(Box<dyn std::error::Error>),

    #[error(transparent)]
    Context(Box<dyn std::error::Error>),
}
