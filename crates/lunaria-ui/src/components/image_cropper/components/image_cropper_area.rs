use crate::components::image_cropper::image_cropper_state::ImageCropperState;
use crate::components::image_cropper::image_cropper_window::FOOTER_HEIGHT;
use crate::components::image_cropper::view_model::image_cropper_view_model::ImageCropperViewModel;
use crate::extensions::view_model_observe::observe_view;
use gpui_kit::component::{ActiveTheme, TITLE_BAR_HEIGHT};
use gpui_kit::{
    Context, CursorStyle, Div, Entity, Hsla, IntoElement, ParentElement, Pixels, Point, Render,
    Styled, Window, div, img, px, relative,
};

pub struct ImageCropperArea {
    view_model: Entity<ImageCropperViewModel>,
}

impl ImageCropperArea {
    pub fn new(view_model: Entity<ImageCropperViewModel>, cx: &mut Context<Self>) -> Self {
        observe_view(&view_model, cx);
        Self { view_model }
    }

    fn render_corners(offset: Pixels, length: Pixels, stroke: Pixels, color: Hsla) -> Div {
        let corner = || div().absolute().size(length).border_color(color);
        div()
            .absolute()
            .inset(offset)
            .child(corner().top_0().left_0().border_t(stroke).border_l(stroke))
            .child(corner().top_0().right_0().border_t(stroke).border_r(stroke))
            .child(
                corner()
                    .bottom_0()
                    .left_0()
                    .border_b(stroke)
                    .border_l(stroke),
            )
            .child(
                corner()
                    .bottom_0()
                    .right_0()
                    .border_b(stroke)
                    .border_r(stroke),
            )
    }

    fn render_selection(&self, cx: &Context<Self>) -> Div {
        let crop = self.view_model.read(cx).cropper_state();
        let (image_width, image_height) = crop.image_size();
        let (x, y, width, height) = crop.rect();

        // 遮罩和选框共用这四条边，单位是整张图片的比例。
        let left = x as f32 / image_width as f32;
        let right = (x + width) as f32 / image_width as f32;
        let top = y as f32 / image_height as f32;
        let bottom = (y + height) as f32 / image_height as f32;

        let theme = cx.theme();
        let mask_color = theme.overlay.alpha(0.5);
        let mask = |x: f32, y: f32, width: f32, height: f32| {
            div()
                .absolute()
                .left(relative(x))
                .top(relative(y))
                .w(relative(width))
                .h(relative(height))
                .bg(mask_color)
        };

        let frame = div()
            .absolute()
            .left(relative(left))
            .top(relative(top))
            .w(relative(right - left))
            .h(relative(bottom - top))
            .cursor(CursorStyle::OpenHand)
            .border_1()
            .border_color(theme.ring)
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .border_1()
                    .border_color(theme.background)
                    .child(div().size_full().border_1().border_color(theme.ring)),
            )
            // 先画描边，再把蓝灰色主体四周各收进 1px。
            .child(Self::render_corners(
                px(-2.),
                px(22.),
                px(6.),
                theme.background,
            ))
            .child(Self::render_corners(px(-1.), px(20.), px(4.), theme.ring));

        div()
            .absolute()
            .inset_0()
            .child(mask(0., 0., 1., top))
            .child(mask(0., bottom, 1., 1. - bottom))
            .child(mask(0., top, left, bottom - top))
            .child(mask(right, top, 1. - right, bottom - top))
            .child(frame)
    }
}

impl Render for ImageCropperArea {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let height = (window.viewport_size().height - TITLE_BAR_HEIGHT - FOOTER_HEIGHT).max(px(1.));
        let crop_state = self.view_model.read(cx).cropper_state();
        let (image_width, image_height) = crop_state.image_size();
        let aspect_ratio = image_width as f32 / image_height as f32;

        div()
            .flex()
            .w_full()
            .h(height)
            .p(px(12.))
            .bg(cx.theme().muted)
            .child(
                div()
                    .relative()
                    .w(height * aspect_ratio)
                    .max_w_full()
                    .aspect_ratio(aspect_ratio)
                    .bg(cx.theme().background)
                    .child(img(crop_state.path.clone()).absolute().size_full())
                    .child(self.render_selection(cx)),
            )
    }
}
