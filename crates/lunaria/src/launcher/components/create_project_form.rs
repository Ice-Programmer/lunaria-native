use crate::launcher::router::{LauncherRoute, LauncherRouter};
use crate::launcher::view_model::create_project_view_model::CreateProjectViewModel;
use gpui_kit::base::input::InputState;
use gpui_kit::base::{Disableable, h_flex, v_flex};
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::WindowExt;
use gpui_kit::component::button::ButtonVariants;
use gpui_kit::component::form::{Field, Form};
use gpui_kit::component::input::Input;
use gpui_kit::{
    App, AppContext, Axis, Context, Entity, FontWeight, IntoElement, ParentElement, Render, Styled,
    Subscription, Window, div, px,
};
use lunaria_ui::components::custom_button::CustomButton;
use lunaria_ui::components::custom_notification::Notification;
use lunaria_ui::components::path_picker::PathPicker;
use lunaria_ui::extensions::focus::FocusExt;
use lunaria_ui::extensions::input_18n::InputI18nExt;
use lunaria_ui::extensions::input_validator::Validator;
use lunaria_ui::extensions::subscribe_input::subscribe_input;
use lunaria_i18n::{i18n_text, keys};
use std::path::PathBuf;

pub struct CreateProjectForm {
    project_name_input: Entity<InputState>,
    project_directory_input: Entity<InputState>,
    project_view_model: Entity<CreateProjectViewModel>,
    _subscriptions: Vec<Subscription>,
}

impl CreateProjectForm {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let project_name_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value("untitled")
                .validate(
                    Validator::new()
                        .max_len(50)
                        .no_control_chars()
                        .forbid_chars(r#"\/:*?"<>|"#)
                        .not_in([".", ".."])
                        .build(),
                )
        });

        let project_directory_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder_i18n(
                    keys::launcher::create_content::DIRECTORY_PLACEHOLDER,
                    "选择项目的父目录",
                    window,
                    cx,
                )
                .default_value(
                    dirs::document_dir()
                        .or_else(dirs::home_dir)
                        .and_then(|path| path.into_os_string().into_string().ok())
                        .unwrap_or_default(),
                )
        });

        let project_view_model = cx.new(CreateProjectViewModel::new);

        let subscriptions = vec![
            subscribe_input(&project_name_input, cx),
            subscribe_input(&project_directory_input, cx),
            CreateProjectViewModel::subscribe(&project_view_model, window, cx),
        ];

        Self {
            project_name_input,
            project_directory_input,
            project_view_model,
            _subscriptions: subscriptions,
        }
    }

    fn parent_directory(&self, cx: &App) -> Option<PathBuf> {
        let directory_value = self.project_directory_input.read(cx).value();
        let project_directory = directory_value.trim();

        let parent = if project_directory == "~" {
            dirs::home_dir()?
        } else if let Some(relative) = project_directory.strip_prefix("~/") {
            dirs::home_dir()?.join(relative)
        } else {
            PathBuf::from(project_directory)
        };

        if !parent.is_absolute() || project_directory.chars().any(char::is_control) {
            return None;
        }

        Some(parent)
    }

    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.project_name_input.read(cx).value().to_string();

        let Some(parent_directory) = self.parent_directory(cx) else {
            window.push_notification(
                Notification::error(i18n_text!(
                    keys::launcher::create_content::INVALID_DIRECTORY,
                    "请选择有效的项目目录"
                )),
                cx,
            );
            return;
        };

        self.project_view_model.update(cx, |view_model, cx| {
            view_model.create_project(name, parent_directory, cx);
        });
    }

    fn render_header_title(&self) -> impl IntoElement {
        div()
            .text_lg()
            .font_weight(FontWeight::SEMIBOLD)
            .child(i18n_text!(
                keys::launcher::create_content::CREATE_PROJECT,
                "新建项目"
            ))
    }

    fn render_form(&self, cx: &Context<Self>) -> impl IntoElement {
        let parent_directory = self.parent_directory(cx);
        let project_name = self.project_name_input.read(cx).value();
        let can_create = parent_directory.is_some() && !project_name.trim().is_empty();
        let creating = self.project_view_model.read(cx).is_creating();
        let preview = parent_directory
            .map(|parent| {
                parent
                    .join(project_name.trim())
                    .to_string_lossy()
                    .into_owned()
            })
            .unwrap_or_default();

        div().w_full().blur_on_mouse_down_out().child(
            Form::new()
                .label_layout(Axis::Horizontal)
                .label_width(px(80.))
                .child(
                    Field::new()
                        .label(i18n_text!(
                            keys::launcher::create_content::PROJECT_NAME,
                            "项目名称"
                        ))
                        .child(Input::new(&self.project_name_input)),
                )
                .child(
                    Field::new()
                        .label(i18n_text!(
                            keys::launcher::create_content::PROJECT_DIRECTORY,
                            "项目位置"
                        ))
                        .child(PathPicker::new(
                            "project-directory",
                            &self.project_directory_input,
                        )),
                )
                .child(
                    Field::new()
                        .label(i18n_text!(
                            keys::launcher::create_content::PROJECT_PATH,
                            "完整路径"
                        ))
                        .child(
                            div()
                                .w_0()
                                .min_w_full()
                                .py_1()
                                .text_sm()
                                .truncate()
                                .text_ellipsis_middle()
                                .text_color(cx.theme().muted_foreground)
                                .child(preview),
                        ),
                )
                .footer(
                    h_flex()
                        .gap_3()
                        .child(
                            CustomButton::new("cancel")
                                .label(i18n_text!(keys::common::CANCEL, "取消"))
                                .cursor_pointer()
                                .text_base()
                                .on_click(|_, _, cx| {
                                    LauncherRouter::navigate(LauncherRoute::Recent, cx);
                                }),
                        )
                        .child(
                            CustomButton::new("save")
                                .label(i18n_text!(
                                    keys::launcher::create_content::CREATE_PROJECT,
                                    "创建项目"
                                ))
                                .disabled(!can_create)
                                .cursor_pointer()
                                .loading(creating)
                                .primary()
                                .text_base()
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.submit(window, cx);
                                })),
                        ),
                ),
        )
    }
}

impl Render for CreateProjectForm {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .size_full()
            .min_w_0()
            .p_6()
            .gap_6()
            .child(self.render_header_title())
            .child(self.render_form(cx))
    }
}
