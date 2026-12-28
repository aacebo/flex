mod array;
mod boolean;
mod error;
mod number;
mod object;
mod string;

pub use array::*;
pub use boolean::*;
pub use error::*;
pub use number::*;
pub use object::*;
pub use string::*;

pub trait Validate {
    fn validate(&self, path: &str, value: &serde_json::Value) -> Result<(), Error>;
}

pub trait Build {
    type Out;

    fn build(self) -> Self::Out;
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Schema<T = AnySchema> {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,

    #[serde(flatten)]
    inner: Box<T>,
}

impl<T> Schema<T> {
    pub fn new(inner: impl Into<T>) -> Self {
        Self {
            message: None,
            required: None,
            inner: Box::new(inner.into()),
        }
    }
}

impl<T> std::ops::Deref for Schema<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl<T> std::ops::DerefMut for Schema<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.inner
    }
}

impl<T> From<T> for Schema<T> {
    fn from(inner: T) -> Self {
        Self {
            message: None,
            required: None,
            inner: inner.into(),
        }
    }
}

impl<T> Validate for Schema<T>
where
    T: Validate,
{
    fn validate(&self, path: &str, value: &serde_json::Value) -> Result<(), Error> {
        if self.required.unwrap_or_default() && value.is_null() {
            return Err((path, self.message.as_deref().unwrap_or("required")).into());
        }

        match self.inner.validate(path, value) {
            Ok(v) => Ok(v),
            Err(err) => {
                if let Some(message) = &self.message {
                    Err(Error::new(path).message(message).error(err))
                } else {
                    Err(err)
                }
            }
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AnySchema {
    Bool(BoolSchema),
    String(StringSchema),
    Int(IntSchema),
    Float(FloatSchema),
    Array(ArraySchema),
    Object(ObjectSchema),
}

impl From<BoolSchema> for AnySchema {
    fn from(value: BoolSchema) -> Self {
        Self::Bool(value)
    }
}

impl From<StringSchema> for AnySchema {
    fn from(value: StringSchema) -> Self {
        Self::String(value)
    }
}

impl From<IntSchema> for AnySchema {
    fn from(value: IntSchema) -> Self {
        Self::Int(value)
    }
}

impl From<FloatSchema> for AnySchema {
    fn from(value: FloatSchema) -> Self {
        Self::Float(value)
    }
}

impl From<ArraySchema> for AnySchema {
    fn from(value: ArraySchema) -> Self {
        Self::Array(value)
    }
}

impl From<ObjectSchema> for AnySchema {
    fn from(value: ObjectSchema) -> Self {
        Self::Object(value)
    }
}

impl Validate for AnySchema {
    fn validate(&self, path: &str, value: &serde_json::Value) -> Result<(), Error> {
        match self {
            Self::Bool(v) => v.validate(path, value),
            Self::String(v) => v.validate(path, value),
            Self::Int(v) => v.validate(path, value),
            Self::Float(v) => v.validate(path, value),
            Self::Array(v) => v.validate(path, value),
            Self::Object(v) => v.validate(path, value),
        }
    }
}

#[doc(hidden)]
pub struct SchemaBuilder<T = AnySchema> {
    message: Option<String>,
    required: Option<bool>,
    inner: T,
}

impl<T> SchemaBuilder<T> {
    pub fn new(inner: impl Into<T>) -> Self {
        Self {
            message: None,
            required: None,
            inner: inner.into(),
        }
    }

    pub fn message(mut self, message: impl std::fmt::Display) -> Self {
        self.message = Some(message.to_string());
        self
    }

    pub fn required(mut self) -> Self {
        self.required = Some(true);
        self
    }
}

impl<T> Build for SchemaBuilder<T> {
    type Out = Schema<T>;

    fn build(self) -> Self::Out {
        Schema {
            message: self.message,
            required: self.required,
            inner: self.inner.into(),
        }
    }
}

impl<T: Build> From<T> for SchemaBuilder<T::Out> {
    fn from(value: T) -> Self {
        SchemaBuilder::new(value.build())
    }
}

impl<T> From<SchemaBuilder<T>> for Schema<T> {
    fn from(value: SchemaBuilder<T>) -> Self {
        value.build()
    }
}
