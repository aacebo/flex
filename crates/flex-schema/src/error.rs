#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct Error {
    path: String,
    rule: Option<String>,
    message: Option<String>,
    errors: Vec<Self>,
}

impl Error {
    pub fn new(path: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            rule: None,
            message: None,
            errors: Default::default(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.rule.is_none() && self.message.is_none() && self.errors.is_empty()
    }

    pub fn rule(mut self, rule: impl std::fmt::Display) -> Self {
        self.rule = Some(rule.to_string());
        self
    }

    pub fn message(mut self, message: impl std::fmt::Display) -> Self {
        self.message = Some(message.to_string());
        self
    }

    pub fn error(mut self, error: impl Into<Self>) -> Self {
        self.errors.push(error.into());
        self
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some(rule) = &self.rule {
            write!(f, "{} @ {}", rule, self.path)?;
        } else {
            write!(f, "{}", self.path)?;
        }

        if let Some(message) = &self.message {
            writeln!(f)?;
            write!(f, "\t{message}")?;
        }

        if !self.errors.is_empty() {
            writeln!(f)?;
        }

        for error in &self.errors {
            writeln!(f, "\t{error}")?;
        }

        Ok(())
    }
}

impl<K, M> From<(K, M)> for Error
where
    K: Into<String>,
    M: Into<String>,
{
    fn from((path, message): (K, M)) -> Self {
        Self::new(path).message(message.into())
    }
}

impl std::error::Error for Error {}
