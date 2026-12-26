use gpui_kit::{Context, IntoElement, Render, Styled, Window};
use lunaria_i18n::{i18n_text, keys};
use lunaria_ui::components::placeholder::Placeholder;

pub struct ScriptPage;

impl ScriptPage {
    pub fn new() -> Self {
        Self {}
    }
}

impl Render for ScriptPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        Placeholder::new(i18n_text!(keys::editor::menu::SCRIPT, "脚本")).size_full()
    }
}
