use gpui_kit::base::input::InputState;
use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::form::{Field, Form};
use gpui_kit::{
    App, AppContext, Context, Div, Entity, IntoElement, ParentElement, Render, Styled, Window,
    WindowKind, div, px, size,
};
use lunaria_i18n::{i18n_text, keys};
use lunaria_ui::components::custom_input::CustomInput;
use lunaria_ui::extensions::input_18n::InputI18nExt;
use lunaria_ui::window::custom_window;
use lunaria_ui::window::custom_window::WindowConfig;

pub struct CreateCharacterSpriteWindow {
    sprite_name: Entity<InputState>,
    sprite_code: Entity<InputState>,
}

impl CreateCharacterSpriteWindow {
    pub fn open(cx: &mut App) {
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
            move |window, cx| Self::new(window, cx),
        );
    }

    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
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

    fn render_footer(&self, _cx: &mut Context<Self>) -> Div {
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
                    .label(i18n_text!(keys::common::SAVE, "保存")),
            )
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
