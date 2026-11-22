use gpui_kit::component::WindowExt;
use gpui_kit::{Context, Window};
use lunaria_app::app_services::AppServices;
use lunaria_core::project::ProjectService;
use lunaria_editor::editor_window::ProjectEditorWindow;
use lunaria_ui::components::custom_notification::Notification;
use std::path::PathBuf;

pub struct OpenProjectViewModel {
    opening: bool,
    project_service: ProjectService,
}

impl OpenProjectViewModel {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            opening: false,
            project_service: AppServices::require_service(cx),
        }
    }

    pub fn is_opening(&self) -> bool {
        self.opening
    }

    pub fn set_opening(&mut self, opening: bool, cx: &mut Context<Self>) {
        self.opening = opening;
        cx.notify();
    }

    pub fn open_project(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_opening() {
            return;
        }

        self.set_opening(true, cx);

        let service = self.project_service.clone();
        let window_handle = window.window_handle();

        AppServices::run_future(
            cx,
            async move { service.open(path).await },
            move |vm, result, cx| {
                vm.set_opening(false, cx);

                let _ = window_handle.update(cx, |_, window, cx| match result {
                    Ok(project) => ProjectEditorWindow::open(project, window, cx),
                    Err(error) => {
                        window.push_notification(Notification::error(error), cx);
                    }
                });
            },
        );
    }
}
