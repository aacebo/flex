use msx_core::CoreError;

#[derive(Debug)]
pub enum ComposeError {
    DirectoryNotFound(String),

    Core(CoreError),
    Sql(sqlx::Error),
    Migrate(sqlx::migrate::MigrateError),
    Json(serde_json::Error),
}

impl From<CoreError> for ComposeError {
    fn from(value: CoreError) -> Self {
        Self::Core(value)
    }
}

impl From<sqlx::Error> for ComposeError {
    fn from(value: sqlx::Error) -> Self {
        Self::Sql(value)
    }
}

impl From<sqlx::migrate::MigrateError> for ComposeError {
    fn from(value: sqlx::migrate::MigrateError) -> Self {
        Self::Migrate(value)
    }
}

impl From<serde_json::Error> for ComposeError {
    fn from(value: serde_json::Error) -> Self {
        Self::Json(value)
    }
}

impl std::fmt::Display for ComposeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DirectoryNotFound(path) => write!(f, "directory `{path}` not found"),
            Self::Core(err) => write!(f, "{err}"),
            Self::Sql(err) => write!(f, "{err}"),
            Self::Migrate(err) => write!(f, "{err}"),
            Self::Json(err) => write!(f, "{err}"),
        }
    }
}

impl std::error::Error for ComposeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Core(err) => Some(err),
            Self::Sql(err) => Some(err),
            Self::Migrate(err) => Some(err),
            Self::Json(err) => Some(err),
            _ => None,
        }
    }
}
