use crate::pages::character::components::character_sprite_toolbar::CharacterSpriteToolbar;
use crate::pages::character::view_model::character_sprite_view_model::CharacterSpriteViewModel;
use crate::pages::character::view_model::character_view_model::CharacterViewModel;
use crate::pages::character::windows::create_character_sprite_window::CreateCharacterSpriteWindow;
use crate::pages::character::windows::create_character_window::CreateCharacterWindow;
use gpui_kit::assets::IconName;
use gpui_kit::base::v_flex;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::{
    AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Window, px, svg,
};
use lunaria_assets::images;
use lunaria_i18n::{i18n_text, keys};
use lunaria_ui::components::empty_state::EmptyState;

pub struct CharacterContent {
    character_view_model: Entity<CharacterViewModel>,
    sprite_view_model: Entity<CharacterSpriteViewModel>,
    character_content_toolbar: Entity<CharacterSpriteToolbar>,
}

impl CharacterContent {
    pub fn new(cx: &mut Context<Self>, view_model: Entity<CharacterViewModel>) -> Self {
        let sprite_view_model = cx.new(CharacterSpriteViewModel::new);

        // 监听角色变化，并同步立绘
        CharacterViewModel::subscribe_with(&view_model, cx, |this, vm, cx| {
            let character_id = vm.read(cx).current_character().map(|c| c.id);

            this.sprite_view_model.update(cx, |vm, cx| {
                vm.set_character_id(character_id, cx);
            });
        });

        // 监听 sprite
        CharacterSpriteViewModel::subscribe(&sprite_view_model, cx);

        Self {
            character_view_model: view_model,
            sprite_view_model: sprite_view_model.clone(),
            character_content_toolbar: cx.new(|_| CharacterSpriteToolbar::new(sprite_view_model)),
        }
    }

    pub fn render_empty(&self, cx: &mut Context<Self>) -> impl IntoElement {
        EmptyState::new(i18n_text!(
            keys::editor::character_page::create_character_window::NO_CHARACTER,
            "角色尚未创建"
        ))
        .illustration(
            svg()
                .data(images::CHARACTER_EMPTY)
                .size(px(160.))
                .text_color(cx.theme().primary),
        )
        .action(
            Button::new("create-character-btn")
                .primary()
                .icon(IconName::Plus)
                .label(i18n_text!(
                    keys::editor::character_page::create_character_window::TITLE,
                    "创建角色"
                ))
                .on_click(cx.listener(|this, _, _, cx| {
                    CreateCharacterWindow::open(cx, this.character_view_model.clone());
                })),
        )
    }

    pub fn render_sprite_empty(&self, cx: &mut Context<Self>) -> impl IntoElement {
        EmptyState::new(i18n_text!(
            keys::editor::character_page::sprite::NO_SPRITE_SETS,
            "还没有立绘组"
        ))
        .illustration(
            svg()
                .data(images::CHARACTER_SPRITE_EMPTY)
                .w(px(200.))
                .h(px(108.))
                .text_color(cx.theme().primary),
        )
        .description(i18n_text!(
            keys::editor::character_page::sprite::SPRITE_SET_HINT,
            "按服装或姿势分组，再添加表情差分"
        ))
        .action(
            Button::new("create-sprite-set-btn")
                .primary()
                .icon(IconName::Plus)
                .label(i18n_text!(
                    keys::editor::character_page::sprite::CREATE_SPRITE_SET,
                    "新建立绘组"
                ))
                .on_click(cx.listener(|this, _, _, cx| {
                    CreateCharacterSpriteWindow::open(cx, this.sprite_view_model.clone());
                })),
        )
    }

    pub fn render_variant_empty(&self, cx: &Context<Self>) -> impl IntoElement {
        let sprite = self.sprite_view_model.read(cx).selected_sprite_set();
        EmptyState::new(i18n_text!(
            keys::editor::character_page::sprite::NO_VARIANTS,
            "「%{set_name}」组还没有差分",
            set_name = sprite.set_name,
        ))
        .illustration(
            svg()
                .data(images::CHARACTER_VARIANT_EMPTY)
                .w(px(85.))
                .h(px(93.))
                .text_color(cx.theme().primary),
        )
        .action(
            Button::new("empty-add-variant")
                .primary()
                .icon(IconName::Plus)
                .label(i18n_text!(
                    keys::editor::character_page::sprite::ADD_VARIANT,
                    "添加差分"
                )),
        )
    }
}

impl Render for CharacterContent {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.character_view_model.read(cx).get_total() == 0 {
            return self.render_empty(cx).into_any_element();
        }

        if self.sprite_view_model.read(cx).get_sprite_total() == 0 {
            return self.render_sprite_empty(cx).into_any_element();
        }

        v_flex()
            .size_full()
            .child(self.character_content_toolbar.clone())
            .child(self.render_variant_empty(cx).into_any_element())
            .into_any_element()
    }
}
