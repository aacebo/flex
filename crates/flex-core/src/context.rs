use crate::{Connections, Scope};

#[derive(Debug, Clone)]
pub struct Context {
    project: String,
    version: Option<String>,
    scope: std::sync::Arc<Scope>,
    connections: std::sync::Arc<Connections>,
}

impl Context {
    pub fn new(project: impl std::fmt::Display) -> Self {
        Context {
            project: project.to_string(),
            version: None,
            scope: Default::default(),
            connections: Default::default(),
        }
    }

    pub fn builder(project: impl std::fmt::Display) -> ContextBuilder {
        ContextBuilder::new(project)
    }

    pub fn project(&self) -> &str {
        &self.project
    }

    pub fn version(&self) -> Option<&str> {
        self.version.as_deref()
    }

    pub fn scope(&self) -> &std::sync::Arc<Scope> {
        &self.scope
    }

    pub fn connections(&self) -> &std::sync::Arc<Connections> {
        &self.connections
    }
}

pub struct ContextBuilder {
    project: String,
    version: Option<String>,
    scope: std::sync::Arc<Scope>,
    connections: std::sync::Arc<Connections>,
}

impl ContextBuilder {
    pub fn new(project: impl std::fmt::Display) -> Self {
        Self {
            project: project.to_string(),
            version: None,
            scope: Default::default(),
            connections: Default::default(),
        }
    }

    pub fn version(mut self, version: impl std::fmt::Display) -> Self {
        self.version = Some(version.to_string());
        self
    }

    pub fn scope(mut self, scope: std::sync::Arc<Scope>) -> Self {
        self.scope = scope;
        self
    }

    pub fn connections(mut self, connections: std::sync::Arc<Connections>) -> Self {
        self.connections = connections;
        self
    }

    pub fn build(self) -> Context {
        Context {
            project: self.project,
            version: self.version,
            scope: self.scope,
            connections: self.connections,
        }
    }
}
