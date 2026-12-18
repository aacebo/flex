#[derive(Debug)]
pub enum RuntimeError {
    FileNotFound(std::path::PathBuf),
    Other(Box<dyn std::error::Error>),
}

impl RuntimeError {
    pub fn boxed(self) -> Box<Self> {
        Box::new(self)
    }
}

impl std::fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::FileNotFound(path) => write!(f, "{}", path.display()),
            Self::Other(err) => write!(f, "{err}"),
        }
    }
}

impl std::error::Error for RuntimeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Other(err) => Some(err.as_ref()),
            _ => None,
        }
    }
}
