use flex_core::Context;

use crate::ScopeContext;

#[async_trait::async_trait]
pub trait Render: Sync + Sync {
    async fn render(&mut self, context: &Context) -> Result<(), Box<dyn std::error::Error>>;
}

#[async_trait::async_trait]
impl Render for serde_json::Value {
    async fn render(&mut self, context: &Context) -> Result<(), Box<dyn std::error::Error>> {
        match self {
            serde_json::Value::String(text) => {
                *text = context.try_scope().await?.render(text)?;
            }
            serde_json::Value::Object(map) => {
                for (key, value) in map {
                    let scope = context.try_scope().await?.child(key)?;
                    let context = context.clone().with_ptr(scope.clone());
                    value.render(&context).await?;
                }
            }
            serde_json::Value::Array(array) => {
                for (i, value) in array.iter_mut().enumerate() {
                    let scope = context.try_scope().await?.child(i.to_string())?;
                    let context = context.clone().with_ptr(scope.clone());
                    value.render(&context).await?;
                }
            }
            _ => {}
        };

        Ok(())
    }
}
