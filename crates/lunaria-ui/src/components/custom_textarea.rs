use gpui_kit::accesskit::ActionData;
use gpui_kit::base::{InputBase, input, input::TextareaState};
use gpui_kit::component::native_menu::NativeMenu;
use gpui_kit::component::{ActiveTheme, Size};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    AccessibleAction, App, Edges, Entity, IntoElement, ParentElement, RenderOnce, Role,
    StatefulInteractiveElement, StyleRefinement, Styled, Window, px, rems,
};
use lunaria_i18n::{i18n_text, keys};
use std::rc::Rc;

#[derive(IntoElement)]
pub struct CustomTextarea {
    state: Entity<TextareaState>,
    frame: InputBase,
}

impl CustomTextarea {
    pub fn new(state: &Entity<TextareaState>) -> Self {
        Self {
            state: state.clone(),
            frame: InputBase::new(("custom-textarea", state.entity_id()))
                .role(Role::MultilineTextInput)
                .flex()
                .w_full()
                .min_w_0()
                .h(rems(6.)) // 默认字体 6 倍高
                .text_sm()
                .line_height(rems(1.25))
                .border_1(),
        }
    }
}

impl Styled for CustomTextarea {
    fn style(&mut self) -> &mut StyleRefinement {
        self.frame.style()
    }
}

impl RenderOnce for CustomTextarea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let size = Size::Medium;

        self.state.update(cx, |input, cx| {
            input.set_editor_style(input::InputEditorStyle {
                selection: cx.theme().selection,
                ..Default::default()
            });

            input.set_editor_paddings(Edges {
                left: size.input_px(),
                right: px(0.),
                top: size.input_py(),
                bottom: size.input_py(),
            });

            input.on_context_menu(Rc::new(|_, caps, position, window, cx| {
                NativeMenu::new()
                    .menu_with_disabled(
                        i18n_text!(keys::common::COPY, "复制"),
                        !caps.is_copyable(),
                        Box::new(input::Copy),
                    )
                    .menu_with_disabled(
                        i18n_text!(keys::common::PASTE, "粘贴"),
                        !caps.is_editable() || cx.read_from_clipboard().is_none(),
                        Box::new(input::Paste),
                    )
                    .separator()
                    .menu(
                        i18n_text!(keys::common::SELECT_ALL, "全选"),
                        Box::new(input::SelectAll),
                    )
                    .show(position, window, cx);
            }))
        });

        let presentation = self.state.read(cx).presentation();
        let focused = !presentation.is_disabled() && presentation.focus_handle().is_focused(window);

        let use_system_font =
            cfg!(target_os = "macos") && cx.theme().font_family.as_ref() == ".SystemUIFont";

        self.frame
            .focused(focused)
            .disabled(presentation.is_disabled())
            .bg(cx.theme().input_background())
            .rounded(cx.theme().radius)
            // 焦点边框
            .when_else(
                focused,
                |frame| frame.border_color(cx.theme().ring),
                |frame| frame.border_color(cx.theme().input),
            ).
            // macOS 字体回退
            when(use_system_font, |mut frame| {
                frame.text_style()
                    .font_family.get_or_insert_with(|| "Helvetica Neue".into());

                frame
            })
            .when(presentation.is_editable(), |frame| {
                let target = self.state.clone();

                frame.on_a11y_action(
                    AccessibleAction::SetValue,
                    move |data, window, cx| {
                        if let Some(ActionData::Value(value)) = data {
                            target.update(cx, |input, cx| {
                                input.replace_all(value.to_string(), window, cx)
                            });
                        }
                    },
                )
            })
            .child(input::Textarea::new(&self.state))
    }
}
