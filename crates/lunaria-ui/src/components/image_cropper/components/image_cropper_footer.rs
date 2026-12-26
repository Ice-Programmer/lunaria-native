use crate::components::custom_button::CustomButton;
use crate::components::image_cropper::image_cropper_state::ImageCropperState;
use crate::components::image_cropper::image_cropper_window::FOOTER_HEIGHT;
use crate::components::image_cropper::view_model::image_cropper_view_model::ImageCropperViewModel;
use crate::extensions::view_model_observe::observe_view;
use lunaria_i18n::{i18n_text, keys};
use gpui_kit::base::h_flex;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, Disableable};
use gpui_kit::{
    ClickEvent, Context, Div, Entity, IntoElement, ParentElement, Render, Styled, Window, div, px,
};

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
        let view_model = self.view_model.read(cx);
        let zoom = view_model.image_zoom();

        let zoom_by = |step: f32| {
            cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.view_model.update(cx, |view_model, cx| {
                    view_model.zoom_image_by(step, cx);
                })
            })
        };

        h_flex()
            .child(
                Button::new("zoom-out")
                    .outline()
                    .label("−")
                    .disabled(zoom <= view_model.min_image_zoom())
                    .on_click(zoom_by(-ImageCropperViewModel::ZOOM_STEP)),
            )
            .child(
                div()
                    .w(px(48.))
                    .text_center()
                    .text_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child(format!("{:.0}%", zoom * 100.)),
            )
            .child(
                Button::new("zoom-in")
                    .outline()
                    .label("+")
                    .disabled(zoom >= ImageCropperViewModel::MAX_IMAGE_ZOOM)
                    .on_click(zoom_by(ImageCropperViewModel::ZOOM_STEP)),
            )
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
                    .label(i18n_text!(keys::common::CANCEL, "取消"))
                    .on_click(|_, window, _| window.remove_window()),
            )
            .child(
                CustomButton::new("crop-confirm")
                    .primary()
                    .label(i18n_text!(keys::common::CONFIRM, "确认"))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.view_model
                            .update(cx, |view_model, cx| view_model.confrim(cx));
                        window.remove_window();
                    })),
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
                            .label(i18n_text!(
                                keys::common::image_cropper::CHANGE_IMAGE,
                                "更换图片"
                            )),
                    ),
            )
            .child(self.render_zoom_btn_group(cx))
            .child(self.render_action_btn(cx))
    }
}
