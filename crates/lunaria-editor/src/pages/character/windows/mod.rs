use gpui_kit::component::form::{Field, Form};
use gpui_kit::component::input::{InputState, Textarea, TextareaState};
use gpui_kit::component::v_flex;
use gpui_kit::{
    App, AppContext, Context, Div, Entity, IntoElement, ParentElement, Render, Styled, Window, div,
    px, rems, size,
};
use lunaria_app::windows::custom_window;
use lunaria_app::windows::custom_window::WindowConfig;
use lunaria_ui::components::custom_input::CustomInput;
use lunaria_ui::extensions::input_18n::InputI18nExt;
use lunaria_ui::i18n::keys;
use lunaria_ui::i18n_text;

pub struct CreateCharacterWindow {
    character_name: Entity<InputState>,
    character_code: Entity<InputState>,
    character_desc: Entity<TextareaState>,
}

impl CreateCharacterWindow {
    pub fn open(cx: &mut App) {
        custom_window::open(
            (),
            WindowConfig {
                title: Some(i18n_text!(
                    keys::editor::character_page::create_character_window::TITLE,
                    "创建角色"
                )),
                size: size(px(620.), px(376.)),
                need_minimizable: false,
                need_fullscreen: false,
                ..Default::default()
            },
            cx,
            Self::new,
        );
    }

    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            character_name: cx.new(|cx| {
                InputState::new(window, cx).placeholder_i18n(
                    keys::editor::character_page::create_character_window::CHARACTER_NAME_PLACEHOLDER,
                    "请输入角色名称",
                    window,
                    cx,
                )
            }),
            character_code: cx.new(|cx| {
                InputState::new(window, cx).placeholder_i18n(
                    keys::editor::character_page::create_character_window::CHARACTER_CODE_PLACEHOLDER,
                    "请输入角色 Code",
                    window,
                    cx,
                )
            }),
            character_desc: cx.new(|cx| TextareaState::new(window, cx)),
        }
    }

    fn render_form(&self) -> Div {
        div().flex_1().child(
            Form::new()
                .child(
                    Field::new()
                        .label(i18n_text!(
                            keys::editor::character_page::CHARACTER_NAME,
                            "角色名称"
                        ))
                        .child(CustomInput::new(&self.character_name).id("character-name")),
                )
                .child(
                    Field::new()
                        .label(i18n_text!(
                            keys::editor::character_page::CHARACTER_CODE,
                            "角色 Code"
                        ))
                        .child(CustomInput::new(&self.character_code).id("character-code")),
                )
                .child(
                    Field::new()
                        .label(i18n_text!(keys::common::DESCRIPTION, "简介"))
                        .child(Textarea::new(&self.character_desc).w_full().h(rems(8.))),
                ),
        )
    }
}

impl Render for CreateCharacterWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex().px_6().size_full().child(self.render_form())
    }
}
