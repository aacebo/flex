use crate::Error;

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct Claims {
    pub aud: String, // Optional. Audience
    pub exp: usize,  // Required (validate_exp defaults to true in validation). Expiration time (as UTC timestamp)
    pub iat: usize,  // Optional. Issued at (as UTC timestamp)
    pub iss: String, // Optional. Issuer
    pub nbf: usize,  // Optional. Not Before (as UTC timestamp)
    pub sub: String, // Optional. Subject (whom token refers to)

    #[serde(flatten)]
    pub properties: serde_json::Map<String, serde_json::Value>,
}

impl Claims {
    pub fn get<T>(&self, key: impl AsRef<str>) -> Option<T>
    where
        T: serde::de::DeserializeOwned,
    {
        let value = self.properties.get(key.as_ref())?;
        serde_json::from_value::<T>(value.clone()).ok()
    }

    pub fn try_get<T>(&self, key: impl AsRef<str>) -> Result<T, Box<dyn std::error::Error>>
    where
        T: serde::de::DeserializeOwned,
    {
        let value = self
            .properties
            .get(key.as_ref())
            .ok_or_else(|| Error::NotFound(key.as_ref().to_string()))?;
        Ok(serde_json::from_value(value.clone())?)
    }
}

pub fn decode(token: &str) -> Result<Claims, Box<dyn std::error::Error>> {
    let claims = jsonwebtoken::dangerous::insecure_decode::<Claims>(token)?.claims;
    Ok(claims)
}
