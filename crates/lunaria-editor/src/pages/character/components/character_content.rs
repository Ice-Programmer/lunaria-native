use crate::pages::character::view_model::character_view_model::CharacterViewModel;
use gpui_kit::{Context, Entity, IntoElement, Render, Styled, Window};
use lunaria_ui::components::placeholder::Placeholder;

pub struct CharacterContent {
    view_model: Entity<CharacterViewModel>,
}

impl CharacterContent {
    pub fn new(cx: &mut Context<Self>, view_model: Entity<CharacterViewModel>) -> Self {
        CharacterViewModel::subscribe(&view_model, cx);

        Self { view_model }
    }
}

impl Render for CharacterContent {

    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Placeholder::new("CHARACTER CONTENT").size_full()
    }
}
