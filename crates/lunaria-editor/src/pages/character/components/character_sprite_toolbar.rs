use crate::pages::character::view_model::character_sprite_view_model::CharacterSpriteViewModel;
use gpui_kit::component::{ActiveTheme, Sizable};
use gpui_kit::component::tab::{Tab, TabBar};
use gpui_kit::{Context, Entity, IntoElement, Render, Styled, Window};

pub struct CharacterSpriteToolbar {
    sprite_view_model: Entity<CharacterSpriteViewModel>,
}

impl CharacterSpriteToolbar {
    pub fn new(sprite_view_model: Entity<CharacterSpriteViewModel>) -> Self {
        Self { sprite_view_model }
    }

    fn render_tabs(&self, cx: &Context<Self>) -> impl Iterator<Item = Tab> {
        self.sprite_view_model
            .read(cx)
            .sprite_set_list()
            .iter()
            .map(|sprite_set| Tab::new().label(sprite_set.set_name.clone()))
    }
}

impl Render for CharacterSpriteToolbar {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        TabBar::new("character-sprite-toolbar")
            .underline()
            .small()
            .w_full()
            .flex_shrink_0()
            .bg(cx.theme().background)
            .pl_4()
            .selected_index(0)
            .children(self.render_tabs(cx))
    }
}
