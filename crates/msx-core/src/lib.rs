pub mod resources;

pub trait Extension: Send + Sync {
    fn name(&self) -> &'static str;
    fn display_name(&self) -> &'static str;
    fn description(&self) -> &'static str;
}

#[async_trait::async_trait]
pub trait Page: Send + Sync {
    type Err: std::error::Error + Send + Sync + 'static;
    type Item: serde::Serialize + serde::de::DeserializeOwned + Send;

    async fn try_next(&mut self) -> Result<Option<Vec<Self::Item>>, Self::Err>;
}

#[doc(hidden)]
#[async_trait::async_trait]
pub trait PageErased {
    async fn try_next(&mut self) -> Result<Option<Vec<serde_json::Value>>, Box<dyn std::error::Error>>;
}

#[async_trait::async_trait]
impl<T: Page> PageErased for T {
    async fn try_next(&mut self) -> Result<Option<Vec<serde_json::Value>>, Box<dyn std::error::Error>> {
        if let Some(items) = Page::try_next(self).await? {
            let mut out = Vec::new();

            for item in &items {
                out.push(serde_json::to_value(item)?);
            }

            Ok(Some(out))
        } else {
            Ok(None)
        }
    }
}
