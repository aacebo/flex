use crate::{Build, Error, SchemaBuilder, Validate};

pub fn bool() -> BoolSchemaBuilder {
    BoolSchemaBuilder
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BoolSchema;

impl Validate for BoolSchema {
    fn validate(&self, path: &str, value: &serde_json::Value) -> Result<(), Error> {
        if !value.is_boolean() {
            return Err(Error::new(path).rule("type"));
        }

        Ok(())
    }
}

#[doc(hidden)]
pub struct BoolSchemaBuilder;

impl Build for BoolSchemaBuilder {
    type Out = SchemaBuilder<BoolSchema>;

    fn build(self) -> Self::Out {
        SchemaBuilder::new(BoolSchema)
    }
}
