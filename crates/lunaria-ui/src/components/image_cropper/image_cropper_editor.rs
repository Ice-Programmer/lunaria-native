use super::image_cropper_state::ImageCropperState;
use crate::components::image_cropper::image_cropper_window::FOOTER_HEIGHT;
use crate::i18n::keys;
use crate::i18n_text;
use gpui_kit::base::{Disableable, v_flex};
use gpui_kit::component::{
    ActiveTheme, Sizable, TITLE_BAR_HEIGHT,
    button::{Button, ButtonVariants},
    h_flex,
};
use gpui_kit::{
    Context, CursorStyle, Div, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, ObjectFit, ParentElement, Pixels, Point, Render, Styled,
    StyledImage, Window, canvas, div, img, px, relative, rgb,
};

pub struct ImageCropperEditor {
    pub image_cropper_state: ImageCropperState,

    // 按下 mouse 时的坐标 & 当前选框的中心
    drag_start_position: Option<(Point<Pixels>, (f32, f32))>,
}

impl ImageCropperEditor {
    pub fn new(state: ImageCropperState) -> Self {
        Self {
            image_cropper_state: state,
            drag_start_position: None,
        }
    }

    fn render_crop_frame(&self, cx: &Context<Self>) -> Div {
        let crop_state = &self.image_cropper_state;
        let (image_width, image_height) = crop_state.image_size();
        let (left, top, crop_width, crop_height) = crop_state.rect();

        div()
            .absolute()
            .left(relative(left as f32 / image_width as f32))
            .top(relative(top as f32 / image_height as f32))
            .w(relative(crop_width as f32 / image_width as f32))
            .h(relative(crop_height as f32 / image_height as f32))
            .cursor(CursorStyle::OpenHand)
            .border_1()
            .border_color(cx.theme().foreground)
            .child(
                div().size_full().border_1().child(
                    div()
                        .size_full()
                        .border_1()
                        .border_1()
                        .border_color(cx.theme().background),
                ),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, _| {
                    this.drag_start_position =
                        Some((event.position, this.image_cropper_state.center))
                }),
            )
    }

    fn render_thunmbnail_image(&self) -> Div {
        let cropper_state = &self.image_cropper_state;
        let (width, height) = ImageCropperState::fit(cropper_state.ratio, 40., 40.);
        div()
            .relative()
            .w(px(width))
            .h(px(height))
            .rounded_md()
            .overflow_hidden()
            .child(cropper_state.picture(0., 0., (width, height)))
    }

    fn render_footer(&self, cx: &Context<Self>) -> Div {
        h_flex()
            .w_full()
            .gap_2()
            .justify_end()
            .items_center()
            .child(
                Button::new("crop-cancel")
                    .outline()
                    .label(i18n_text!(keys::common::CANCEL, "取消")),
            )
            .child(
                Button::new("crop-confirm")
                    .primary()
                    .label(i18n_text!(keys::common::CONFIRM, "确认")),
            )
    }

    fn render_preview_area(&self, avaiable_height: Pixels, cx: &Context<Self>) -> Div {
        let crop_state = &self.image_cropper_state;
        let (image_width, image_height) = crop_state.image_size();
        let aspect_ratio = image_width as f32 / image_height as f32;

        div()
            .w_full()
            .px_4()
            .h(avaiable_height)
            .flex()
            .bg(cx.theme().muted)
            .child(
                div()
                    .relative()
                    .w(avaiable_height * aspect_ratio)
                    .max_w_full()
                    .aspect_ratio(aspect_ratio)
                    .bg(cx.theme().background) // 只铺在原图下方，浅色主题下是白色
                    .child(img(crop_state.path.clone()).absolute().size_full())
                    .child(self.render_crop_frame(cx)),
            )
    }
}

impl Render for ImageCropperEditor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let height = (window.viewport_size().height - TITLE_BAR_HEIGHT - FOOTER_HEIGHT).max(px(1.));

        v_flex()
            .size_full()
            .child(self.render_preview_area(height, cx))
            .child(self.render_footer(cx))
    }
}
