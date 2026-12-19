use crate::pages::character::components::character_sprite_toolbar::CharacterSpriteToolbar;
use crate::pages::character::view_model::character_view_model::CharacterViewModel;
use crate::pages::character::windows::create_character_window::CreateCharacterWindow;
use gpui_kit::assets::IconName;
use gpui_kit::base::v_flex;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::{
    AppContext, Context, Div, Entity, FontWeight, IntoElement, ParentElement, Render, Styled,
    Window, div, px, svg,
};
use lunaria_assets::images;
use lunaria_i18n::{i18n_text, keys};
use lunaria_ui::components::placeholder::Placeholder;

pub struct CharacterContent {
    view_model: Entity<CharacterViewModel>,
    character_content_toolbar: Entity<CharacterSpriteToolbar>,
}

impl CharacterContent {
    pub fn new(cx: &mut Context<Self>, view_model: Entity<CharacterViewModel>) -> Self {
        CharacterViewModel::subscribe(&view_model, cx);

        Self {
            view_model,
            character_content_toolbar: cx.new(|_| CharacterSpriteToolbar::new()),
        }
    }

    pub fn render_empty(&self, cx: &mut Context<Self>) -> Div {
        v_flex()
            .size_full()
            .items_center()
            .justify_center()
            .gap_2()
            .child(
                svg()
                    .data(images::CHARACTER_EMPTY)
                    .size(px(160.))
                    .text_color(cx.theme().primary),
            )
            .child(
                div()
                    .text_xl()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(i18n_text!(
                        keys::editor::character_page::create_character_window::NO_CHARACTER,
                        "角色尚未创建"
                    )),
            )
            .child(
                Button::new("create-character-btn")
                    .primary()
                    .icon(IconName::Plus)
                    .label(i18n_text!(
                        keys::editor::character_page::create_character_window::TITLE,
                        "创建角色"
                    ))
                    .on_click(cx.listener(|this, _, _, cx| {
                        CreateCharacterWindow::open(cx, this.view_model.clone());
                    })),
            )
    }
}

impl Render for CharacterContent {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view_model = self.view_model.read(cx);

        if view_model.get_total() == 0 {
            return self.render_empty(cx);
        }

        v_flex()
            .size_full()
            .child(self.character_content_toolbar.clone())
            .child(Placeholder::new("CHARACTER CONTENT").size_full())
    }
}
