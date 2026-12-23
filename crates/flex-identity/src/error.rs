#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Json(#[from] serde_json::Error),

    #[error("{0} not found")]
    NotFound(String),

    #[error("Unauthorized: expected scopes `{expected}, found {found}`")]
    Scopes { expected: String, found: String },
}
