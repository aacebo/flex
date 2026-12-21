use msx_core::CoreError;

#[derive(Debug)]
pub enum ComposeError {
    DirectoryNotFound(String),

    Core(CoreError),
    Extension(ExtensionError),
    Resource(ResourceError),
    Sql(sqlx::Error),
    Migrate(sqlx::migrate::MigrateError),
    Json(serde_json::Error),
    Uuid(uuid::Error),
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

impl From<uuid::Error> for ComposeError {
    fn from(value: uuid::Error) -> Self {
        Self::Uuid(value)
    }
}

impl From<ExtensionError> for ComposeError {
    fn from(value: ExtensionError) -> Self {
        Self::Extension(value)
    }
}

impl From<ResourceError> for ComposeError {
    fn from(value: ResourceError) -> Self {
        Self::Resource(value)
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
            Self::Uuid(err) => write!(f, "{err}"),
            Self::Extension(err) => write!(f, "{err}"),
            Self::Resource(err) => write!(f, "{err}"),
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
            Self::Uuid(err) => Some(err),
            Self::Extension(err) => Some(err),
            Self::Resource(err) => Some(err),
            _ => None,
        }
    }
}

#[derive(Debug)]
pub enum ExtensionError {
    NotFound { name: String },
    Incompatible { name: String, target: String },
}

impl ExtensionError {
    pub fn not_found(name: impl std::fmt::Display) -> Self {
        Self::NotFound { name: name.to_string() }
    }

    pub fn incompatible(name: impl std::fmt::Display, target: impl std::fmt::Display) -> Self {
        Self::Incompatible {
            name: name.to_string(),
            target: target.to_string(),
        }
    }
}

impl std::fmt::Display for ExtensionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotFound { name } => write!(f, "Extension `{name}` not found"),
            Self::Incompatible { name, target } => write!(f, "Extension `{name}` is incompatible with `{target}`"),
        }
    }
}

impl std::error::Error for ExtensionError {}

#[derive(Debug)]
pub enum ResourceError {
    NotFound { name: String },
    TenantNotFound { name: String, tenant_id: uuid::Uuid },
}

impl ResourceError {
    pub fn not_found(name: impl std::fmt::Display) -> Self {
        Self::NotFound { name: name.to_string() }
    }

    pub fn tenant_not_found(name: impl std::fmt::Display, tenant_id: uuid::Uuid) -> Self {
        Self::TenantNotFound {
            name: name.to_string(),
            tenant_id,
        }
    }
}

impl std::fmt::Display for ResourceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotFound { name } => write!(f, "Resource `{name}` not found"),
            Self::TenantNotFound { name, tenant_id } => {
                write!(f, "Tenant with id `{tenant_id}` could not be found for resource `{name}`")
            }
        }
    }
}

impl std::error::Error for ResourceError {}
