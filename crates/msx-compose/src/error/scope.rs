#[derive(Debug)]
pub enum ScopeError {
    FieldNotFound { path: String, name: String },
    Template(minijinja::Error),
}

impl ScopeError {
    pub fn field_not_found(path: impl std::fmt::Display, name: impl std::fmt::Display) -> Self {
        Self::FieldNotFound {
            path: path.to_string(),
            name: name.to_string(),
        }
    }
}

impl From<minijinja::Error> for ScopeError {
    fn from(value: minijinja::Error) -> Self {
        Self::Template(value)
    }
}

impl std::fmt::Display for ScopeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::FieldNotFound { path, name } => write!(f, "field `{name}` at `{path}` not found "),
            Self::Template(err) => write!(f, "{err}"),
        }
    }
}

impl std::error::Error for ScopeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Template(err) => Some(err),
            _ => None,
        }
    }
}
