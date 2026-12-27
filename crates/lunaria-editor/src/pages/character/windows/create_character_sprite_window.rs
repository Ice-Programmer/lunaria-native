use crate::pages::character::view_model::character_sprite_view_model::CharacterSpriteViewModel;
use gpui_kit::base::input::InputState;
use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::component::Disableable;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::form::{Field, Form};
use gpui_kit::{
    App, AppContext, Context, Div, Entity, IntoElement, ParentElement, Render, Styled, Window,
    WindowKind, div, px, size,
};
use lunaria_core::character_sprite_set::dto::CreateCharacterSpriteSetDTO;
use lunaria_i18n::{i18n_text, keys};
use lunaria_ui::components::custom_input::CustomInput;
use lunaria_ui::extensions::input_18n::InputI18nExt;
use lunaria_ui::window::custom_window;
use lunaria_ui::window::custom_window::WindowConfig;

pub struct CreateCharacterSpriteWindow {
    sprite_name: Entity<InputState>,
    sprite_code: Entity<InputState>,
    sprite_view_model: Entity<CharacterSpriteViewModel>,
}

impl CreateCharacterSpriteWindow {
    pub fn open(cx: &mut App, view_model: Entity<CharacterSpriteViewModel>) {
        custom_window::open(
            (),
            WindowConfig {
                title: Some(
                    i18n_text!(
                        keys::editor::character_page::create_sprite_set_window::TITLE,
                        "创建立绘组"
                    )
                    .into(),
                ),
                size: size(px(400.), px(140.)),
                need_minimizable: false,
                need_fullscreen: false,
                need_fps_window: false,
                kind: WindowKind::Floating,
                ..Default::default()
            },
            cx,
            move |window, cx| Self::new(window, cx, view_model),
        );
    }

    pub fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
        view_model: Entity<CharacterSpriteViewModel>,
    ) -> Self {
        CharacterSpriteViewModel::subscribe(&view_model, cx);

        Self {
            sprite_name: cx.new(|cx| {
                InputState::new(window, cx).placeholder_i18n(
                    keys::editor::character_page::create_sprite_set_window::SET_NAME_PLACEHOLDER,
                    "例如：校服",
                    window,
                    cx,
                )
            }),
            sprite_code: cx.new(|cx| {
                InputState::new(window, cx).placeholder_i18n(
                    keys::editor::character_page::create_sprite_set_window::SET_CODE_PLACEHOLDER,
                    "例如：uniform",
                    window,
                    cx,
                )
            }),
            sprite_view_model: view_model,
        }
    }

    fn render_form(&self) -> Div {
        div().flex_1().child(
            Form::new()
                .columns(2)
                .child(
                    Field::new()
                        .required(true)
                        .label(i18n_text!(
                            keys::editor::character_page::create_sprite_set_window::SET_NAME,
                            "立绘组名称"
                        ))
                        .child(CustomInput::new(&self.sprite_name).id("sprite-name")),
                )
                .child(
                    Field::new()
                        .required(true)
                        .label(i18n_text!(
                            keys::editor::character_page::create_sprite_set_window::SET_CODE,
                            "立绘组 Code"
                        ))
                        .child(CustomInput::new(&self.sprite_code).id("sprite-code")),
                ),
        )
    }

    fn render_footer(&self, cx: &mut Context<Self>) -> Div {
        h_flex()
            .w_full()
            .justify_end()
            .gap_2()
            .child(
                Button::new("cancel-create-sprite")
                    .outline()
                    .label(i18n_text!(keys::common::CANCEL, "取消"))
                    .on_click(|_, window, _| window.remove_window()),
            )
            .child(
                Button::new("submit-create-sprite")
                    .primary()
                    .disabled(self.sprite_view_model.read(cx).loading())
                    .label(i18n_text!(keys::common::SAVE, "保存"))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.submit(window, cx);
                    })),
            )
    }

    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(character_id) = self.sprite_view_model.read(cx).get_character_id() else {
            return;
        };

        let dto = CreateCharacterSpriteSetDTO {
            sprite_name: self.sprite_name.read(cx).value().to_string(),
            sprite_code: self.sprite_code.read(cx).value().to_string(),
            character_id,
        };

        self.sprite_view_model.update(cx, |vm, cx| {
            vm.create_character_sprite_set(dto, window, cx);
        })
    }
}

impl Render for CreateCharacterSpriteWindow {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .px_6()
            .pb_3()
            .gap_2()
            .size_full()
            .child(self.render_form())
            .child(self.render_footer(cx))
    }
}
