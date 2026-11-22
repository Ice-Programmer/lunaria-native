use gpui_kit::component::WindowExt;
use gpui_kit::{Context, Entity, EventEmitter, Subscription, Window};
use lunaria_core::project::{Project, ProjectService};
use lunaria_ui::components::custom_notification::Notification;

use lunaria_app::app_services::AppServices;

pub enum RecentProjectsEvent {
    Started,
    Loaded,
    SearchChanged,
    Failed(String),
}

pub struct RecentProjectsViewModel {
    loading: bool,
    query: String,
    recent_projects: Vec<Project>,
    project_service: ProjectService,
}

impl EventEmitter<RecentProjectsEvent> for RecentProjectsViewModel {}

impl RecentProjectsViewModel {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            loading: false,
            query: String::new(),
            recent_projects: Vec::new(),
            project_service: AppServices::require_service(cx),
        }
    }

    pub fn subscribe<T: 'static>(
        view_model: &Entity<Self>,
        window: &mut Window,
        cx: &mut Context<T>,
    ) -> Subscription {
        cx.subscribe_in(view_model, window, |_, _, event, window, cx| {
            cx.notify();

            if let RecentProjectsEvent::Failed(error) = event {
                window.push_notification(Notification::error(error.clone()), cx);
            }
        })
    }

    pub fn is_loading(&self) -> bool {
        self.loading
    }

    pub fn recent_projects(&self) -> &[Project] {
        &self.recent_projects
    }

    pub fn query(&self) -> &str {
        &self.query
    }

    pub fn set_query(&mut self, query: &str, cx: &mut Context<Self>) {
        let query = query.trim().to_lowercase();
        if self.query == query {
            return;
        }

        self.query = query;
        cx.emit(RecentProjectsEvent::SearchChanged);
    }

    pub fn filtered_projects(&self) -> impl Iterator<Item = &Project> {
        self.recent_projects().iter().filter(|project| {
            self.query.is_empty() || project.name().to_lowercase().contains(&self.query)
        })
    }

    pub fn load_recent(&mut self, cx: &mut Context<Self>) {
        if self.loading {
            return;
        }

        self.loading = true;
        cx.emit(RecentProjectsEvent::Started);

        let service = self.project_service.clone();

        AppServices::run_future(
            cx,
            async move { service.list_recent().await },
            |vm, result, cx| {
                vm.loading = false;

                let event = match result {
                    Ok(projects) => {
                        vm.recent_projects = projects;
                        RecentProjectsEvent::Loaded
                    }
                    Err(error) => RecentProjectsEvent::Failed(error),
                };

                cx.emit(event);
            },
        );
    }
}
