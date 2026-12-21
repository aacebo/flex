#[derive(Debug)]
pub struct CoreError {
    source: Option<Box<dyn std::error::Error>>,
    fields: std::collections::BTreeMap<String, serde_json::Value>,
    errors: Vec<Self>,
}

impl CoreError {
    pub fn from_message(message: impl std::fmt::Display) -> Self {
        Self {
            source: Some(Box::new(ErrorMessage::from(message.to_string()))),
            fields: Default::default(),
            errors: Default::default(),
        }
    }

    pub fn from_error(error: impl Into<Box<dyn std::error::Error>>) -> Self {
        Self {
            source: Some(error.into()),
            fields: Default::default(),
            errors: Default::default(),
        }
    }

    pub fn field(mut self, name: impl std::fmt::Display, value: impl Into<serde_json::Value>) -> Self {
        self.fields.insert(name.to_string(), value.into());
        self
    }

    pub fn error(mut self, error: impl Into<Box<dyn std::error::Error>>) -> Self {
        self.errors.push(Self::from_error(error));
        self
    }
}

impl std::fmt::Display for CoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some(source) = &self.source {
            write!(f, "{source}")?;
        }

        for error in &self.errors {
            write!(f, "\t{error}")?;
        }

        Ok(())
    }
}

impl std::error::Error for CoreError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.source.as_deref()
    }
}

impl From<std::io::Error> for CoreError {
    fn from(error: std::io::Error) -> Self {
        Self::from_error(error)
    }
}

impl From<serde_json::Error> for CoreError {
    fn from(error: serde_json::Error) -> Self {
        Self::from_error(error)
    }
}

impl From<minijinja::Error> for CoreError {
    fn from(error: minijinja::Error) -> Self {
        Self::from_error(error)
    }
}

impl From<Box<dyn std::error::Error>> for CoreError {
    fn from(error: Box<dyn std::error::Error>) -> Self {
        Self::from_error(error)
    }
}

#[derive(Debug, Clone)]
pub struct ErrorMessage {
    source: Option<String>,
    message: String,
}

impl From<String> for ErrorMessage {
    fn from(message: String) -> Self {
        Self { source: None, message }
    }
}

impl std::fmt::Display for ErrorMessage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some(source) = &self.source {
            write!(f, "[{}] => {}", source, self.message)
        } else {
            write!(f, "{}", self.message)
        }
    }
}

impl std::error::Error for ErrorMessage {}
