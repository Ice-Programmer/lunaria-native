use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::component::avatar::Avatar;
use gpui_kit::component::{ActiveTheme, Sizable};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    App, Div, FontWeight, IntoElement, ParentElement, Pixels, RenderOnce, Styled, Window, div, px,
};
use lunaria_core::character::vo::CharacterVO;
use lunaria_i18n::{i18n_text, keys};

#[derive(IntoElement)]
pub struct CharacterSidebarCard {
    character: CharacterVO,
}

impl CharacterSidebarCard {
    const CHARACTER_AVATAR_SIZE: Pixels = px(36.0);

    pub fn new(character: CharacterVO) -> Self {
        Self { character }
    }

    fn render_avatar(&self, cx: &mut App) -> impl IntoElement {
        Avatar::new()
            .with_size(Self::CHARACTER_AVATAR_SIZE)
            .rounded_md()
            .text_color(cx.theme().primary)
            .when_some(self.character.character_avatar.clone(), |avatar, path| {
                avatar.src(path)
            })
    }

    fn render_character_summary(&self, cx: &mut App) -> Div {
        v_flex()
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .child(self.character.character_name.clone()),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(i18n_text!(
                        keys::editor::character_page::sprite::SUMMARY,
                        "立绘 %{sprite_num} · 差分 %{variant_num}",
                        sprite_num = self.character.character_summary.sprite_num,
                        variant_num = 100,
                    )),
            )
    }
}

impl RenderOnce for CharacterSidebarCard {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        h_flex()
            .w_full()
            .items_center()
            .gap_2()
            .child(self.render_avatar(cx))
            .child(self.render_character_summary(cx))
    }
}
