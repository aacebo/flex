use crate::inject;

#[derive(Debug, Default, Clone)]
pub struct Context {
    properties: inject::Container,
}

impl Context {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with<T: Send + Sync + std::any::Any>(mut self, value: T) -> Self {
        if let Some(context) = (&value as &dyn std::any::Any).downcast_ref::<Self>() {
            self.properties.extend(context.properties.clone());
            self
        } else {
            self.properties.add(value.into());
            self
        }
    }

    pub fn with_ptr<T: Send + Sync + std::any::Any>(mut self, value: std::sync::Arc<T>) -> Self {
        self.properties.add(value);
        self
    }

    pub fn with_key<T: Send + Sync + std::any::Any>(mut self, key: impl AsRef<str>, value: T) -> Self {
        self.properties.add_key(key, value.into());
        self
    }

    pub fn with_factory<T, F, Fut>(mut self, factory: F) -> Self
    where
        T: std::any::Any + Send + Sync,
        F: Fn() -> Fut + Send + Sync + 'static,
        Fut: Future<Output = T> + Send + 'static,
    {
        self.properties.add_factory(factory);
        self
    }

    pub fn with_factory_keyed<T, F, Fut>(mut self, key: impl AsRef<str>, factory: F) -> Self
    where
        T: std::any::Any + Send + Sync,
        F: Fn() -> Fut + Send + Sync + 'static,
        Fut: Future<Output = T> + Send + 'static,
    {
        self.properties.add_factory_key(key, factory);
        self
    }
}

impl std::ops::Deref for Context {
    type Target = inject::Container;

    fn deref(&self) -> &Self::Target {
        &self.properties
    }
}
