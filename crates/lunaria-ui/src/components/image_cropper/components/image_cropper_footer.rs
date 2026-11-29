use crate::components::custom_button::CustomButton;
use crate::components::image_cropper::image_cropper_state::ImageCropperState;
use crate::components::image_cropper::image_cropper_window::FOOTER_HEIGHT;
use crate::components::image_cropper::view_model::image_cropper_view_model::ImageCropperViewModel;
use crate::extensions::view_model_observe::observe_view;
use crate::i18n::keys;
use crate::i18n_text;
use gpui_kit::base::h_flex;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::{Context, Div, Entity, IntoElement, ParentElement, Render, Styled, Window, div, px};

pub struct ImageCropperFooter {
    view_model: Entity<ImageCropperViewModel>,
}

impl ImageCropperFooter {
    pub fn new(view_model: Entity<ImageCropperViewModel>, cx: &mut Context<Self>) -> Self {
        observe_view(&view_model, cx);

        Self { view_model }
    }

    fn render_thunmbnail_image(&self, cx: &Context<Self>) -> Div {
        let cropper_state = self.view_model.read(cx).cropper_state();
        let (width, height) = ImageCropperState::fit(cropper_state.ratio, 40., 40.);
        div()
            .relative()
            .w(px(width))
            .h(px(height))
            .rounded_md()
            .overflow_hidden()
            .child(cropper_state.picture(0., 0., (width, height)))
            .child(
                div()
                    .absolute()
                    .size_full()
                    .rounded_md()
                    .border_1()
                    .border_color(cx.theme().border),
            )
    }

    fn render_zoom_btn_group(&self, cx: &Context<Self>) -> Div {
        h_flex()
            .child(Button::new("zoom-out").outline().label("−"))
            .child(
                div()
                    .w(px(48.))
                    .text_center()
                    .text_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child("100%"),
            )
            .child(Button::new("zoom-in").outline().label("+"))
    }

    fn render_action_btn(&self, cx: &Context<Self>) -> Div {
        h_flex()
            .flex_1()
            .min_w_0()
            .justify_end()
            .gap_2()
            .child(
                CustomButton::new("crop-cancel")
                    .outline()
                    .label(i18n_text!(keys::common::CANCEL, "取消")),
            )
            .child(
                CustomButton::new("crop-confirm")
                    .primary()
                    .label(i18n_text!(keys::common::CONFIRM, "确认")),
            )
    }
}

impl Render for ImageCropperFooter {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .w_full()
            .h(FOOTER_HEIGHT)
            .flex_shrink_0()
            .px_3()
            .border_t_1()
            .border_color(cx.theme().border)
            .child(
                h_flex()
                    .flex_1()
                    .min_w_0()
                    .gap_2()
                    .child(self.render_thunmbnail_image(cx))
                    .child(
                        Button::new("crop-change-image")
                            .ghost()
                            .text_color(cx.theme().muted_foreground)
                            .label("更换图片"),
                    ),
            )
            .child(self.render_zoom_btn_group(cx))
            .child(self.render_action_btn(cx))
    }
}
