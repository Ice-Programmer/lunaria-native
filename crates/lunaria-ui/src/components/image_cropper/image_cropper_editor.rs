use super::image_cropper_state::ImageCropperState;
use crate::components::image_cropper::components::image_cropper_footer::ImageCropperFooter;
use crate::components::image_cropper::image_cropper_window::FOOTER_HEIGHT;
use gpui_kit::base::v_flex;
use gpui_kit::component::{ActiveTheme, TITLE_BAR_HEIGHT};
use gpui_kit::{
    AppContext, Context, CursorStyle, Div, Entity, InteractiveElement, IntoElement, MouseButton,
    MouseDownEvent, ParentElement, Pixels, Point, Render, Styled, View, Window, div, img, px,
    relative,
};

pub struct ImageCropperEditor {
    pub image_cropper_state: ImageCropperState,

    // 按下 mouse 时的坐标 & 当前选框的中心
    drag_start_position: Option<(Point<Pixels>, (f32, f32))>,

    footer: Entity<ImageCropperFooter>,
}

impl ImageCropperEditor {
    pub fn new(state: ImageCropperState, cx: &mut Context<Self>) -> Self {
        Self {
            image_cropper_state: state.clone(),
            drag_start_position: None,
            footer: cx.new(|_| ImageCropperFooter::new(state.clone())),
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
            .child(self.footer.clone())
    }
}
