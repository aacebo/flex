use std::sync::Arc;

use tokio::sync::OnceCell;

use crate::CoreError;

type Value = Arc<dyn std::any::Any + Send + Sync>;
type Factory = Arc<dyn Fn() -> std::pin::Pin<Box<dyn Future<Output = Value> + Send>> + Send + Sync>;

#[derive(Default, Clone)]
pub struct Container {
    entries: std::collections::HashMap<Key, Entry>,
}

impl Container {
    pub async fn get<T: Send + Sync + std::any::Any>(&self) -> Option<Arc<T>> {
        let type_id = std::any::TypeId::of::<T>();
        self.try_get_by_type(type_id).await.ok()
    }

    pub async fn try_get<T: Send + Sync + std::any::Any>(&self) -> Result<Arc<T>, Box<dyn std::error::Error>> {
        let type_id = std::any::TypeId::of::<T>();
        self.try_get_by_type(type_id).await
    }

    pub async fn get_by_type<T: Send + Sync + std::any::Any>(&self, type_id: std::any::TypeId) -> Option<Arc<T>> {
        let entry = self
            .entries
            .iter()
            .find_map(|(key, value)| if key == &type_id { Some(value) } else { None })?;

        entry.resolve().await
    }

    pub async fn try_get_by_type<T: Send + Sync + std::any::Any>(
        &self,
        type_id: std::any::TypeId,
    ) -> Result<Arc<T>, Box<dyn std::error::Error>> {
        let entry = self
            .entries
            .iter()
            .find_map(|(key, value)| if key == &type_id { Some(value) } else { None })
            .ok_or_else(|| CoreError::from_message(format!("type `{}` not found", std::any::type_name::<T>())))?;

        entry.try_resolve().await
    }

    pub async fn get_by_key<T: Send + Sync + std::any::Any>(&self, key: impl AsRef<str>) -> Option<Arc<T>> {
        let entry = self
            .entries
            .iter()
            .find_map(|(k, v)| if k == key.as_ref() { Some(v) } else { None })?;

        entry.resolve().await
    }

    pub async fn try_get_by_key<T: Send + Sync + std::any::Any>(
        &self,
        key: impl AsRef<str>,
    ) -> Result<Arc<T>, Box<dyn std::error::Error>> {
        let entry = self
            .entries
            .iter()
            .find_map(|(k, v)| if k == key.as_ref() { Some(v) } else { None })
            .ok_or_else(|| CoreError::from_message(format!("type `{}` not found", std::any::type_name::<T>())))?;

        let value = entry.try_resolve().await?;
        Ok(value)
    }
}

impl Container {
    pub fn add<T: Send + Sync + std::any::Any>(&mut self, value: Arc<T>) {
        self.entries.insert(Key::of::<T>(), Entry::Value(value));
    }

    pub fn add_key<T: Send + Sync + std::any::Any>(&mut self, key: impl AsRef<str>, value: Arc<T>) {
        self.entries.insert(Key::of::<T>().alias(key.as_ref()), Entry::Value(value));
    }

    pub fn add_factory<T, F, Fut>(&mut self, factory: F)
    where
        T: std::any::Any + Send + Sync,
        F: Fn() -> Fut + Send + Sync + 'static,
        Fut: Future<Output = T> + Send + 'static,
    {
        let factory: Factory = Arc::new(move || {
            let future = factory();
            Box::pin(async move { Arc::new(future.await) as Value })
        });

        self.entries.insert(Key::of::<T>(), Entry::Factory(factory, OnceCell::new()));
    }

    pub fn add_factory_key<T, F, Fut>(&mut self, key: impl AsRef<str>, factory: F)
    where
        T: std::any::Any + Send + Sync,
        F: Fn() -> Fut + Send + Sync + 'static,
        Fut: Future<Output = T> + Send + 'static,
    {
        let factory: Factory = Arc::new(move || {
            let future = factory();
            Box::pin(async move { Arc::new(future.await) as Value })
        });

        self.entries
            .insert(Key::of::<T>().alias(key.as_ref()), Entry::Factory(factory, OnceCell::new()));
    }
}

impl std::fmt::Debug for Container {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Container").finish_non_exhaustive()
    }
}

impl Extend<(Key, Entry)> for Container {
    fn extend<T: IntoIterator<Item = (Key, Entry)>>(&mut self, iter: T) {
        self.entries.extend(iter)
    }
}

impl IntoIterator for Container {
    type Item = (Key, Entry);
    type IntoIter = std::collections::hash_map::IntoIter<Key, Entry>;

    fn into_iter(self) -> Self::IntoIter {
        self.entries.into_iter()
    }
}

#[derive(Clone)]
pub enum Entry {
    Value(Value),
    Factory(Factory, OnceCell<Value>),
}

impl Entry {
    pub async fn resolve<T: Send + Sync + std::any::Any>(&self) -> Option<Arc<T>> {
        match self {
            Self::Value(v) => v.clone().downcast().ok(),
            Self::Factory(f, v) => v.get_or_init(f.as_ref()).await.clone().downcast().ok(),
        }
    }

    pub async fn try_resolve<T: Send + Sync + std::any::Any>(&self) -> Result<Arc<T>, Box<dyn std::error::Error>> {
        let value = self.resolve().await;
        let value = value.ok_or_else(|| {
            let message = format!("failed to downcast to type `{}`", std::any::type_name::<T>());
            CoreError::from_message(message)
        })?;

        Ok(value)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Key {
    type_id: std::any::TypeId,
    name: Option<String>,
}

impl Key {
    pub fn of<T: 'static>() -> Self {
        Self {
            type_id: std::any::TypeId::of::<T>(),
            name: None,
        }
    }

    pub fn alias(mut self, name: impl std::fmt::Display) -> Self {
        self.name = Some(name.to_string());
        self
    }
}

impl From<std::any::TypeId> for Key {
    fn from(type_id: std::any::TypeId) -> Self {
        Self { type_id, name: None }
    }
}

impl PartialEq<std::any::TypeId> for Key {
    fn eq(&self, other: &std::any::TypeId) -> bool {
        &self.type_id == other
    }
}

impl PartialEq<str> for Key {
    fn eq(&self, other: &str) -> bool {
        self.name.as_ref().map(|v| v == other).unwrap_or_default()
    }
}
