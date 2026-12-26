use gpui_kit::component::ActiveTheme;
use gpui_kit::component::tab::{Tab, TabBar};
use gpui_kit::{Context, IntoElement, Render, Styled, Window};
use lunaria_i18n::{i18n_text, keys::editor::character_page::placeholder};

pub struct CharacterSpriteToolbar {}

impl CharacterSpriteToolbar {
    pub fn new() -> Self {
        Self {}
    }
}

impl Render for CharacterSpriteToolbar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        TabBar::new("character-sprite-toolbar")
            .underline()
            .w_full()
            .flex_shrink_0()
            .bg(cx.theme().background)
            .pl_4()
            .selected_index(0)
            .child(Tab::new().label(i18n_text!(placeholder::ACCOUNT, "账号")))
            .child(Tab::new().label(i18n_text!(placeholder::PROFILE, "个人资料")))
            .child(Tab::new().label(i18n_text!(placeholder::DOCUMENTS, "文档")))
    }
}
