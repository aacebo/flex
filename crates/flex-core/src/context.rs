use crate::{Account, inject};

#[derive(Debug, Clone)]
pub struct Context {
    account: Account,
    properties: inject::Container,
}

impl Context {
    pub fn new(account: Account) -> Self {
        Self {
            account,
            properties: Default::default(),
        }
    }

    pub fn account(&self) -> &Account {
        &self.account
    }

    pub fn with<T: Send + Sync + std::any::Any>(mut self, value: T) -> Self {
        self.properties.add(value);
        self
    }

    pub fn with_key<T: Send + Sync + std::any::Any>(mut self, key: impl AsRef<str>, value: T) -> Self {
        self.properties.add_key(key, value);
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
