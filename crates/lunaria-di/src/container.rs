use crate::{Backend, BuildService, RepositoryResolver, SourceKind, resolve_repository};
use anyhow::Result;

#[derive(Clone)]
pub struct ServiceContainer {
    backend: Backend,
    source_kind: SourceKind,
}

impl ServiceContainer {
    pub fn new(backend: Backend, source_kind: SourceKind) -> Self {
        Self { backend, source_kind }
    }

    pub fn service<T: BuildService<Self>>(&self) -> Result<T> {
        T::build(self)
    }
}

impl RepositoryResolver for ServiceContainer {
    fn current_repository<T: 'static>(&self) -> Result<T> {
        resolve_repository(self.source_kind, &self.backend)
    }
}
