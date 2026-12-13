use crate::pages::character::components::character_content::CharacterContent;
use crate::pages::character::components::character_sidebar::CharacterSidebar;
use crate::pages::character::view_model::character_view_model::CharacterViewModel;
use gpui_kit::component::h_flex;
use gpui_kit::{
    AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Window, div, px,
};

pub struct CharacterPage {
    sidebar: Entity<CharacterSidebar>,
    content: Entity<CharacterContent>,
}

const CHARACTER_SIDEBAR_WIDTH: f32 = 200.0;

impl CharacterPage {
    pub fn new(cx: &mut Context<Self>, window: &mut Window) -> Self {
        let view_model = cx.new(|cx| CharacterViewModel::new(cx));

        // init list character
        view_model.update(cx, |vm, cx| vm.list_character(cx));

        Self {
            sidebar: cx.new(|cx| CharacterSidebar::new(cx, window, view_model.clone())),
            content: cx.new(|cx| CharacterContent::new(cx, view_model)),
        }
    }
}

impl Render for CharacterPage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .relative()
            .size_full()
            .child(
                div()
                    .h_full()
                    .w(px(CHARACTER_SIDEBAR_WIDTH))
                    .child(self.sidebar.clone()),
            )
            .child(div().h_full().flex_1().child(self.content.clone()))
    }
}
