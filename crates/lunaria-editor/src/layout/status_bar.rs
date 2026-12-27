use gpui_kit::component::ActiveTheme;
use gpui_kit::{Context, IntoElement, Render, Styled, Window, px};
use lunaria_i18n::{i18n_text, keys};
use lunaria_ui::components::placeholder::Placeholder;

const STATUS_BAR_HEIGHT: f32 = 24.;

pub struct EditorStatusBar;

impl Render for EditorStatusBar {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Placeholder::new(i18n_text!(keys::editor::STATUS_BAR, "状态栏"))
            .w_full()
            .h(px(STATUS_BAR_HEIGHT))
            .bg(cx.theme().status_bar)
            .border_t_1()
            .border_color(cx.theme().status_bar_border)
    }
}
