use crate::{Build, Error, SchemaBuilder, Validate};

pub fn int() -> IntSchemaBuilder {
    IntSchemaBuilder::new()
}

pub fn float() -> FloatSchemaBuilder {
    FloatSchemaBuilder::new()
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct IntSchema {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<i64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<i64>,
}

impl Validate for IntSchema {
    fn validate(&self, path: &str, value: &serde_json::Value) -> Result<(), Error> {
        let Some(value) = value.as_i64() else {
            return Err(Error::new(path).rule("type"));
        };

        if let Some(min) = self.min
            && value < min
        {
            return Err(Error::new(path).rule("min"));
        }

        if let Some(max) = self.max
            && value > max
        {
            return Err(Error::new(path).rule("max"));
        }

        Ok(())
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FloatSchema {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
}

impl Validate for FloatSchema {
    fn validate(&self, path: &str, value: &serde_json::Value) -> Result<(), Error> {
        let Some(value) = value.as_f64() else {
            return Err(Error::new(path).rule("type"));
        };

        if let Some(min) = self.min
            && value < min
        {
            return Err(Error::new(path).rule("min"));
        }

        if let Some(max) = self.max
            && value > max
        {
            return Err(Error::new(path).rule("max"));
        }

        Ok(())
    }
}

#[doc(hidden)]
#[derive(Default)]
pub struct IntSchemaBuilder {
    min: Option<i64>,
    max: Option<i64>,
}

impl IntSchemaBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn min(mut self, value: i64) -> Self {
        self.min = Some(value);
        self
    }

    pub fn max(mut self, value: i64) -> Self {
        self.max = Some(value);
        self
    }
}

impl Build for IntSchemaBuilder {
    type Out = SchemaBuilder<IntSchema>;

    fn build(self) -> Self::Out {
        SchemaBuilder::new(IntSchema {
            min: self.min,
            max: self.max,
        })
    }
}

#[doc(hidden)]
#[derive(Default)]
pub struct FloatSchemaBuilder {
    min: Option<f64>,
    max: Option<f64>,
}

impl FloatSchemaBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn min(mut self, value: f64) -> Self {
        self.min = Some(value);
        self
    }

    pub fn max(mut self, value: f64) -> Self {
        self.max = Some(value);
        self
    }
}

impl Build for FloatSchemaBuilder {
    type Out = SchemaBuilder<FloatSchema>;

    fn build(self) -> Self::Out {
        SchemaBuilder::new(FloatSchema {
            min: self.min,
            max: self.max,
        })
    }
}
