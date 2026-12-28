use crate::{Build, Error, Schema, SchemaBuilder, Validate};

pub fn array(items: impl Into<Schema>) -> ArraySchemaBuilder {
    ArraySchemaBuilder::new(items.into())
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ArraySchema {
    pub items: Schema,
}

impl Validate for ArraySchema {
    fn validate(&self, path: &str, value: &serde_json::Value) -> Result<(), Error> {
        let Some(value) = value.as_array() else {
            return Err(Error::new(path).rule("type"));
        };

        let mut error = Error::new(path);

        for (i, item) in value.iter().enumerate() {
            if let Err(err) = self.items.validate(&format!("{path}/{i}"), item) {
                error = error.error(err);
            }
        }

        Ok(())
    }
}

#[doc(hidden)]
pub struct ArraySchemaBuilder {
    items: Schema,
}

impl ArraySchemaBuilder {
    pub fn new(items: impl Into<Schema>) -> Self {
        Self { items: items.into() }
    }
}

impl Build for ArraySchemaBuilder {
    type Out = SchemaBuilder<ArraySchema>;

    fn build(self) -> Self::Out {
        SchemaBuilder::new(ArraySchema { items: self.items })
    }
}
