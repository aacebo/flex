use crate::{Build, Error, SchemaBuilder, Validate};

pub fn string() -> StringSchemaBuilder {
    StringSchemaBuilder::new()
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct StringSchema {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub pattern: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_length: Option<usize>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_length: Option<usize>,
}

impl Validate for StringSchema {
    fn validate(&self, path: &str, value: &serde_json::Value) -> Result<(), Error> {
        let Some(value) = value.as_str() else {
            return Err(Error::new(path).rule("type"));
        };

        if let Some(pattern) = &self.pattern {
            let exp = regex::Regex::new(pattern).map_err(|err| Error::new(path).rule("pattern").message(err))?;

            if !exp.is_match(value.as_ref()) {
                return Err(Error::new(path).rule("pattern"));
            }
        }

        if let Some(min_length) = self.min_length
            && value.len() < min_length
        {
            return Err(Error::new(path).rule("min_length"));
        }

        if let Some(max_length) = self.max_length
            && value.len() > max_length
        {
            return Err(Error::new(path).rule("max_length"));
        }

        Ok(())
    }
}

#[doc(hidden)]
#[derive(Default)]
pub struct StringSchemaBuilder {
    format: Option<String>,
    pattern: Option<String>,
    min_length: Option<usize>,
    max_length: Option<usize>,
}

impl StringSchemaBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn format(mut self, format: impl std::fmt::Display) -> Self {
        self.format = Some(format.to_string());
        self
    }

    pub fn pattern(mut self, pattern: impl std::fmt::Display) -> Self {
        self.pattern = Some(pattern.to_string());
        self
    }

    pub fn min_length(mut self, min_length: impl Into<usize>) -> Self {
        self.min_length = Some(min_length.into());
        self
    }

    pub fn max_length(mut self, max_length: impl Into<usize>) -> Self {
        self.max_length = Some(max_length.into());
        self
    }
}

impl Build for StringSchemaBuilder {
    type Out = SchemaBuilder<StringSchema>;

    fn build(self) -> Self::Out {
        SchemaBuilder::new(StringSchema {
            format: self.format,
            pattern: self.pattern,
            min_length: self.min_length,
            max_length: self.max_length,
        })
    }
}
