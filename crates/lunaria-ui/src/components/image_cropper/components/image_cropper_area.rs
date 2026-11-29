use crate::components::image_cropper::image_cropper_state::ImageCropperState;
use crate::components::image_cropper::image_cropper_window::FOOTER_HEIGHT;
use gpui_kit::component::{ActiveTheme, TITLE_BAR_HEIGHT};
use gpui_kit::{
    Context, CursorStyle, Div, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, Pixels, Point, Render, Styled, Window, div, img, px, relative,
};

pub struct ImageCropperArea {
    image_cropper_state: ImageCropperState,

    // 按下 mouse 时的坐标 & 当前选框的中心
    drag_start_position: Option<(Point<Pixels>, (f32, f32))>,
}

impl ImageCropperArea {
    pub fn new(image_cropper_state: ImageCropperState) -> Self {
        Self {
            image_cropper_state,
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
}

impl Render for ImageCropperArea {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let height = (window.viewport_size().height - TITLE_BAR_HEIGHT - FOOTER_HEIGHT).max(px(1.));
        let crop_state = &self.image_cropper_state;
        let (image_width, image_height) = crop_state.image_size();
        let aspect_ratio = image_width as f32 / image_height as f32;

        div()
            .w_full()
            .px_4()
            .h(height)
            .flex()
            .bg(cx.theme().muted)
            .p(px(12.))
            .child(
                div()
                    .relative()
                    .w(height * aspect_ratio)
                    .max_w_full()
                    .aspect_ratio(aspect_ratio)
                    .bg(cx.theme().background)
                    .child(img(crop_state.path.clone()).absolute().size_full())
                    .child(self.render_crop_frame(cx)),
            )
    }
}
