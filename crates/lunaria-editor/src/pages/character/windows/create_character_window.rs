use crate::pages::character::view_model::character_view_model::{
    CharacterViewModel, CreateCharacterForm,
};
use gpui_kit::base::input::{InputState, TextareaState};
use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::form::{Field, Form};
use gpui_kit::{
    App, AppContext, Context, Div, Entity, IntoElement, ParentElement, Render, Styled, Window,
    WindowKind, div, px, size,
};
use lunaria_i18n::{i18n_text, keys};
use lunaria_ui::components::custom_field::CustomField;
use lunaria_ui::components::custom_input::CustomInput;
use lunaria_ui::components::custom_textarea::CustomTextarea;
use lunaria_ui::components::image_cropper::image_cropper::{ImageCropper, ImageProps};
use lunaria_ui::extensions::input_18n::InputI18nExt;
use lunaria_ui::window::custom_window;
use lunaria_ui::window::custom_window::WindowConfig;

pub struct CreateCharacterWindow {
    character_name: Entity<InputState>,
    character_code: Entity<InputState>,
    character_desc: Entity<TextareaState>,
    character_avatar: Entity<ImageCropper>,
    view_model: Entity<CharacterViewModel>,
}

impl CreateCharacterWindow {
    pub fn open(cx: &mut App, view_model: Entity<CharacterViewModel>) {
        custom_window::open(
            (),
            WindowConfig {
                title: Some(
                    i18n_text!(
                        keys::editor::character_page::create_character_window::TITLE,
                        "创建角色"
                    )
                    .into(),
                ),
                size: size(px(500.), px(320.)),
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

    fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
        view_model: Entity<CharacterViewModel>,
    ) -> Self {
        CharacterViewModel::subscribe(&view_model, cx);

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
            character_avatar: cx.new(|_| ImageCropper::new(ImageProps { ratio: (1, 1), height: 90. })),
            view_model,
        }
    }

    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let form = CreateCharacterForm {
            name: self.character_name.read(cx).value().to_string(),
            code: self.character_code.read(cx).value().to_string(),
            description: self.character_desc.read(cx).value().to_string(),
            avatar_crop: self.character_avatar.read(cx).confirmed_crop(),
        };

        self.view_model.update(cx, |vm, cx| {
            vm.create_character(form, window, cx);
        })
    }

    fn render_form(&self) -> Div {
        div().flex_1().child(
            Form::new()
                .child(
                    Field::new()
                        .required(true)
                        .label(i18n_text!(
                            keys::editor::character_page::CHARACTER_NAME,
                            "角色名称"
                        ))
                        .child(CustomInput::new(&self.character_name).id("character-name")),
                )
                .child(
                    CustomField::new()
                        .required(true)
                        .label(i18n_text!(
                            keys::editor::character_page::CHARACTER_CODE,
                            "角色 Code"
                        ))
                        .tooltip(i18n_text!(keys::editor::character_page::create_character_window::CHARACTER_CODE_HELP, "用于在脚本中快速定位角色的标识"))
                        .child(CustomInput::new(&self.character_code).id("character-code")),
                ),
        )
    }
    fn render_avatar(&self) -> Div {
        v_flex()
            .text_sm()
            .child(i18n_text!(
                keys::editor::character_page::create_character_window::CHARACTER_AVATAR,
                "角色头像",
            ))
            .child(self.character_avatar.clone())
    }

    fn render_description(&self) -> Div {
        div().child(
            Form::new().child(
                Field::new()
                    .label(i18n_text!(keys::common::DESCRIPTION, "简介"))
                    .child(CustomTextarea::new(&self.character_desc)),
            ),
        )
    }

    fn render_footer(&self, cx: &mut Context<Self>) -> Div {
        let vm = self.view_model.read(cx);

        h_flex()
            .w_full()
            .justify_end()
            .gap_2()
            .child(
                Button::new("cancel-create-character")
                    .outline()
                    .label(i18n_text!(keys::common::CANCEL, "取消"))
                    .on_click(|_, window, _| window.remove_window()),
            )
            .child(
                Button::new("submit-create-character")
                    .primary()
                    .label(i18n_text!(keys::common::SAVE, "保存"))
                    .loading(vm.is_creating())
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.submit(window, cx);
                    })),
            )
    }
}

impl Render for CreateCharacterWindow {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .px_6()
            .pb_3()
            .size_full()
            .gap_2()
            .child(
                h_flex()
                    .items_start()
                    .gap_2()
                    .child(self.render_avatar())
                    .child(self.render_form()),
            )
            .child(self.render_description())
            .child(self.render_footer(cx).mt_auto())
    }
}
