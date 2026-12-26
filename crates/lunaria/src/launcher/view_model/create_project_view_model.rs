use std::path::PathBuf;

use gpui_kit::component::WindowExt;
use gpui_kit::{Context, Entity, EventEmitter, Subscription, Window};
use lunaria_core::project::{Project, ProjectService};
use lunaria_i18n::{i18n_text, keys};
use lunaria_ui::components::custom_notification::Notification;

use lunaria_app::app_services::AppServices;

pub enum CreateProjectEvent {
    Started,
    Created(Project),
    Failed(String),
}

pub struct CreateProjectViewModel {
    creating: bool,
    project_service: ProjectService,
}

impl EventEmitter<CreateProjectEvent> for CreateProjectViewModel {}

impl CreateProjectViewModel {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            creating: false,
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

            let notification = match event {
                CreateProjectEvent::Started => return,
                CreateProjectEvent::Created(project) => {
                    Notification::success(i18n_text!(
                        keys::launcher::create_content::PROJECT_CREATED,
                        "已创建项目「%{name}」",
                        name = project.name()
                    ))
                }
                CreateProjectEvent::Failed(error) => Notification::error(error.clone()),
            };
            window.push_notification(notification, cx);
        })
    }

    pub fn is_creating(&self) -> bool {
        self.creating
    }

    pub fn create_project(
        &mut self,
        name: String,
        parent_directory: PathBuf,
        cx: &mut Context<Self>,
    ) {
        if self.creating {
            return;
        }

        self.creating = true;
        cx.emit(CreateProjectEvent::Started);

        let service = self.project_service.clone();

        AppServices::run_future(
            cx,
            async move { service.create(name, parent_directory).await },
            |vm, result, cx| {
                vm.creating = false;

                let event = match result {
                    Ok(project) => CreateProjectEvent::Created(project),
                    Err(error) => CreateProjectEvent::Failed(error),
                };
                cx.emit(event);
            },
        );
    }
}
