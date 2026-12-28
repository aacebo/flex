use crate::{Build, Error, Schema, SchemaBuilder, Validate};

pub fn object() -> ObjectSchemaBuilder {
    ObjectSchemaBuilder::new()
}

#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct ObjectSchema {
    #[serde(flatten)]
    pub fields: std::collections::BTreeMap<String, Schema>,
}

impl ObjectSchema {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Validate for ObjectSchema {
    fn validate(&self, path: &str, value: &serde_json::Value) -> Result<(), Error> {
        let Some(object) = value.as_object() else {
            return Err(Error::new(path).rule("type"));
        };

        let mut error = Error::new(path);

        for (name, schema) in &self.fields {
            let path = format!("{path}/{name}");
            let value = object.get(name).unwrap_or_default();

            if let Err(err) = schema.validate(&path, value) {
                error = error.error(err);
            }
        }

        if !error.is_empty() {
            return Err(error);
        }

        Ok(())
    }
}

#[doc(hidden)]
#[derive(Default)]
pub struct ObjectSchemaBuilder {
    fields: std::collections::BTreeMap<String, Schema>,
}

impl ObjectSchemaBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn field(mut self, name: impl Into<String>, schema: impl Into<Schema>) -> Self {
        self.fields.insert(name.into(), schema.into());
        self
    }
}

impl Build for ObjectSchemaBuilder {
    type Out = SchemaBuilder<ObjectSchema>;

    fn build(self) -> Self::Out {
        SchemaBuilder::new(ObjectSchema { fields: self.fields })
    }
}
