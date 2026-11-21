use std::{fmt::Display, future::Future, sync::Arc};

use gpui_kit::{App, Context, Global};
use lunaria_core::project::ProjectService;
use lunaria_database::DatabaseManager;
use lunaria_database::project::Repository as ProjectRepository;
use lunaria_di::{Backend, BuildService, RepositoryResolver, SourceKind, resolve_repository};
use tokio::runtime::Handle;

#[derive(Clone)]
pub struct AppServices {
    pub project_service: Arc<ProjectService>,
    pub runtime: Handle,
    backend: Backend,
    source_kinds: SourceKind,
}

impl Global for AppServices {}

impl RepositoryResolver for AppServices {
    fn current_repository<T: 'static>(&self) -> anyhow::Result<T> {
        resolve_repository(self.source_kinds, &self.backend)
    }
}

impl AppServices {
    pub fn service<T: BuildService<Self>>(&self) -> anyhow::Result<T> {
        T::build(self)
    }

    pub fn require_service<T: BuildService<Self>>(cx: &App) -> T {
        cx.global::<Self>()
            .service::<T>()
            .expect("failed to resolve service")
    }
}

impl AppServices {
    pub async fn new(databases: Arc<DatabaseManager>, runtime: Handle) -> Self {
        let project_service = Arc::new(ProjectService::new(Arc::new(ProjectRepository::new(
            databases.clone(),
        ))));

        Self {
            project_service,
            runtime,
            backend: databases,
            // currently fixed Local
            source_kinds: SourceKind::Local,
        }
    }

    pub fn run<R, E, F, O>(
        cx: &mut App,
        operation: impl FnOnce(Self) -> F,
        on_result: impl FnOnce(Result<R, String>, &mut App) -> O + 'static,
    ) where
        R: Send + 'static,
        E: Display + Send + 'static,
        F: Future<Output = Result<R, E>> + Send + 'static,
    {
        let services = cx.global::<Self>().clone();
        let task = services.runtime.clone().spawn(operation(services));

        cx.spawn(async move |cx| {
            let result = task
                .await
                .map_err(|error| format!("Task execution failed: {error}"))
                .and_then(|result| result.map_err(|error| format!("{error:#}")));

            let _ = cx.update(move |cx| on_result(result, cx));
        })
        .detach();
    }

    pub fn run_future<V, R, E>(
        cx: &mut Context<V>,
        task: impl Future<Output = Result<R, E>> + Send + 'static,
        on_result: impl FnOnce(&mut V, Result<R, String>, &mut Context<V>) + 'static,
    ) where
        V: 'static,
        R: Send + 'static,
        E: Display + Send + 'static,
    {
        let handle = cx.global::<Self>().runtime.spawn(task);
        let vm = cx.entity();

        cx.spawn(async move |_, cx| {
            let result = match handle.await {
                Ok(result) => result.map_err(|error| format!("{error:#}")),
                Err(error) => Err(format!("Task execution failed: {error}")),
            };

            let _ = vm.update(cx, |vm, cx| on_result(vm, result, cx));
        })
        .detach();
    }
}
