#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Tenant {
    pub id: uuid::Uuid,
    pub external_id: String,
    pub provider: Provider,
    pub name: String,
    pub domain: Option<String>,

    #[sqlx(json)]
    pub properties: serde_json::Map<String, serde_json::Value>,
    pub created_at: time::OffsetDateTime,
    pub updated_at: time::OffsetDateTime,
}

#[derive(Debug, Clone)]
pub enum Provider {
    Azure,
    Aws,
    GCloud,
    Other(String),
}

impl Provider {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Azure => "azure",
            Self::Aws => "aws",
            Self::GCloud => "gcloud",
            Self::Other(value) => value,
        }
    }
}

impl std::fmt::Display for Provider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl std::str::FromStr for Provider {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(s.to_string()))
    }
}

impl From<String> for Provider {
    fn from(value: String) -> Self {
        match value.as_str() {
            "azure" => Self::Azure,
            "aws" => Self::Aws,
            "gcloud" => Self::GCloud,
            _ => Self::Other(value),
        }
    }
}

impl sqlx::Type<sqlx::Sqlite> for Provider {
    fn type_info() -> <sqlx::Sqlite as sqlx::Database>::TypeInfo {
        <String as sqlx::Type<sqlx::Sqlite>>::type_info()
    }
}

impl<'a> sqlx::Encode<'a, sqlx::Sqlite> for Provider {
    fn encode_by_ref(
        &self,
        buf: &mut <sqlx::Sqlite as sqlx::Database>::ArgumentBuffer,
    ) -> Result<sqlx::encode::IsNull, sqlx::error::BoxDynError> {
        <String as sqlx::Encode<'a, sqlx::Sqlite>>::encode(self.as_str().to_owned(), buf)
    }
}

impl<'a> sqlx::Decode<'a, sqlx::Sqlite> for Provider {
    fn decode(value: <sqlx::Sqlite as sqlx::Database>::ValueRef<'a>) -> Result<Self, sqlx::error::BoxDynError> {
        Ok(<String as sqlx::Decode<'a, sqlx::Sqlite>>::decode(value)?.into())
    }
}
