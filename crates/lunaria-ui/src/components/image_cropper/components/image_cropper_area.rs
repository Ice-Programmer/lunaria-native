use crate::components::image_cropper::image_cropper_window::FOOTER_HEIGHT;
use crate::components::image_cropper::view_model::image_cropper_view_model::ImageCropperViewModel;
use crate::extensions::view_model_observe::observe_view;
use gpui_kit::component::{ActiveTheme, TITLE_BAR_HEIGHT};
use gpui_kit::{
    Canvas, Context, CursorStyle, Div, Entity, Hsla, InteractiveElement, IntoElement, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, Point, Render, Size,
    Styled, Window, canvas, div, img, px, relative,
};

#[derive(Clone, Copy)]
struct DragStartPosition {
    // 按下鼠标时，光标在窗口中的位置
    mouse_position: Point<Pixels>,
    // 按下鼠标时，裁剪框中心在原图的位置
    crop_center: (f32, f32),
}

pub struct ImageCropperArea {
    view_model: Entity<ImageCropperViewModel>,
    drag_start_position: Option<DragStartPosition>,
}

impl ImageCropperArea {
    const PREVIEW_IMAGE_PANDING: Pixels = px(12.);

    pub fn new(view_model: Entity<ImageCropperViewModel>, cx: &mut Context<Self>) -> Self {
        observe_view(&view_model, cx);
        Self {
            view_model,
            drag_start_position: None,
        }
    }

    fn drag_to(
        &mut self,
        mouse_position: Point<Pixels>,
        image_preview_size: Size<Pixels>,
        cx: &mut Context<Self>,
    ) {
        let Some(drag_start_position) = self.drag_start_position else {
            return;
        };

        // 计算鼠标位移
        let mouse_delta = mouse_position - drag_start_position.mouse_position;

        self.view_model.update(cx, |view_model, cx| {
            let (width, height) = view_model.cropper_state().image_size();

            let x = drag_start_position.crop_center.0
                + (mouse_delta.x / image_preview_size.width) * width as f32;
            let y = drag_start_position.crop_center.1
                + (mouse_delta.y / image_preview_size.height) * height as f32;

            view_model.move_crop_center_to((x, y), cx);
        });
    }

    fn drag_events(&self, cx: &mut Context<Self>) -> Canvas<()> {
        let this = cx.weak_entity();

        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let area = this.clone();

                // 处理鼠标拖动事件
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                    if !phase.capture() {
                        return;
                    }

                    let _ = area.update(cx, |area, cx| {
                        if event.dragging() {
                            area.drag_to(event.position, bounds.size, cx);
                        } else {
                            // 左键已松开
                            area.drag_start_position = None;
                        }
                    });
                });

                // 处理鼠标松开事件
                window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                    if !phase.capture() || event.button != MouseButton::Left {
                        return;
                    }

                    let _ = this.update(cx, |area, cx| {
                        area.drag_to(event.position, bounds.size, cx);
                        area.drag_start_position = None;
                    });
                })
            },
        )
        .absolute()
        .inset_0()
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
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|area, event: &MouseDownEvent, _, cx| {
                    area.drag_start_position = Some(DragStartPosition {
                        mouse_position: event.position,
                        crop_center: area.view_model.read(cx).cropper_state().center,
                    })
                }),
            )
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

    fn render_image(&self, cx: &mut Context<Self>) -> Div {
        let view_model = self.view_model.read(cx);

        let cropper_state = view_model.cropper_state();
        let origin_position = view_model.relative_image_origin_position();
        let zoom = view_model.image_zoom();

        div()
            .absolute()
            .left(relative(origin_position.x))
            .top(relative(origin_position.y))
            .w(relative(zoom))
            .h(relative(zoom))
            .bg(cx.theme().background)
            .child(img(cropper_state.path.clone()).absolute().size_full())
            .child(self.render_selection(cx))
            .child(self.drag_events(cx))
    }
}

impl Render for ImageCropperArea {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let height = (window.viewport_size().height - TITLE_BAR_HEIGHT - FOOTER_HEIGHT);
        let crop_state = self.view_model.read(cx).cropper_state();
        let (image_width, image_height) = crop_state.image_size();
        let aspect_ratio = image_width as f32 / image_height as f32;

        div()
            .flex()
            .items_center()
            .justify_center()
            .h(height)
            .p(Self::PREVIEW_IMAGE_PANDING)
            .bg(cx.theme().muted)
            .child(
                div()
                    .relative()
                    .w((height - Self::PREVIEW_IMAGE_PANDING * 2.).max(px(1.)) * aspect_ratio)
                    .max_w_full()
                    .aspect_ratio(aspect_ratio)
                    .overflow_hidden()
                    .child(self.render_image(cx)),
            )
    }
}
