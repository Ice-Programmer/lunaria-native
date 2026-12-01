use crate::components::image_cropper::image_cropper_window::FOOTER_HEIGHT;
use crate::components::image_cropper::view_model::image_cropper_view_model::ImageCropperViewModel;
use crate::extensions::view_model_observe::observe_view;
use gpui_kit::component::{ActiveTheme, TITLE_BAR_HEIGHT};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    Canvas, Context, CursorStyle, Div, Entity, Hsla, InteractiveElement, IntoElement, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, Point, Render, Size,
    Styled, Window, canvas, div, hsla, img, px, relative,
};
use crate::components::image_cropper::image_cropper_state::ImageCropperState;

#[derive(Clone, Copy)]
enum CropCorner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl CropCorner {
    fn direction(self) -> Point<f32> {
        match self {
            Self::TopLeft => Point::new(-1., -1.),
            Self::TopRight => Point::new(1., -1.),
            Self::BottomLeft => Point::new(-1., 1.),
            Self::BottomRight => Point::new(1., 1.),
        }
    }
}

#[derive(Clone, Copy)]
enum FramePart {
    Body,
    Corner(CropCorner),
}

#[derive(Clone, Copy)]
struct DragStartPosition {
    // 按下鼠标时，光标在窗口中的位置
    mouse_position: Point<Pixels>,
    target: DragTarget,
}

#[derive(Clone, Copy)]
enum DragTarget {
    // 按下时的裁剪框中心，单位是原图像素
    CropFrame {
        center: Point<f32>,
    },
    // 按下时的图片左上角位置，以预览区宽高为单位
    Image {
        origin: Point<f32>,
    },
    // 处理裁剪框角的缩放
    CropCorner {
        corner: CropCorner,
        current_zoom: f32,
    },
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

        // 图片位移需要考虑当前图片缩放
        let image_delta = Point::new(
            mouse_delta.x / image_preview_size.width,
            mouse_delta.y / image_preview_size.height,
        );

        self.view_model
            .update(cx, |view_model, cx| match drag_start_position.target {
                DragTarget::CropFrame { center } => {
                    // 将鼠标位移换算成原图像素，再加上按下时的裁剪框中心
                    let (width, height) = view_model.cropper_state().image_size();
                    let x = center.x + image_delta.x * width as f32;
                    let y = center.y + image_delta.y * height as f32;
                    view_model.move_crop_center_to((x, y), cx);
                }
                DragTarget::CropCorner {
                    corner,
                    current_zoom,
                } => {
                    let (width, height) = view_model.cropper_state().image_size();

                    let delta =
                        Point::new(image_delta.x * width as f32, image_delta.y * height as f32);

                    view_model.resize_crop_from_corner(corner.direction(), current_zoom, delta, cx);
                }
                DragTarget::Image { origin } => {
                    // 图片原点按照预览区宽高计量，乘回倍率得到预览区中的位移
                    let preview_delta = image_delta * view_model.image_zoom();
                    view_model.drag_image_to(origin + preview_delta, cx);
                }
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

    fn corner_handle(corner: CropCorner, outline: Hsla, fill: Hsla) -> Div {
        let direction = corner.direction();
        let left = direction.x < 0.0;
        let top = direction.y < 0.0;

        // 每个 L 型由两条相邻的边组成，且为双层结构
        let stroke = |inset: Pixels, width: Pixels, color: Hsla| {
            div()
                .absolute()
                .inset(inset)
                .border_color(color)
                .when(left, |el| el.border_l(width))
                .when(!left, |el| el.border_r(width))
                .when(top, |el| el.border_t(width))
                .when(!top, |el| el.border_b(width))
        };

        let offset = px(-2.0);

        div()
            .absolute()
            .size(px(22.))
            .max_w(relative(0.5))
            .max_h(relative(0.5))
            .when(left, |el| el.left(offset))
            .when(!left, |el| el.right(offset))
            .when(top, |el| el.top(offset))
            .when(!top, |el| el.bottom(offset))
            // 左上、右下用 ↖↘ 指针，右上、左下用 ↗↙ 指针
            .when(left == top, |el| {
                el.cursor(CursorStyle::ResizeUpLeftDownRight)
            })
            .when(left != top, |el| {
                el.cursor(CursorStyle::ResizeUpRightDownLeft)
            })
            .child(stroke(px(0.), px(6.), outline))
            .child(stroke(px(1.), px(4.), fill))
    }

    fn render_selection(&self, cx: &Context<Self>) -> Div {
        let cropper_state = self.view_model.read(cx).cropper_state();
        let (image_width, image_height) = cropper_state.image_size();
        let (width, height) = (image_width as f32, image_height as f32);
        let (fit_width, fit_height) = ImageCropperState::fit(cropper_state.ratio, width, height);

        // 选框占整张图片的比例，绘制时保留小数
        let frame_width = (fit_width / cropper_state.zoom / width).min(1.0);
        let frame_height = (fit_height / cropper_state.zoom / height).min(1.0);
        let (center_x, center_y) = cropper_state.center;

        let left = (center_x / width - frame_width / 2.0).clamp(0.0, 1.0 - frame_width);
        let top = (center_y / height - frame_height / 2.0).clamp(0.0, 1.0 - frame_height);
        let right = left + frame_width;
        let bottom = top + frame_height;

        let mask = |x: f32, y: f32, width: f32, height: f32| {
            div()
                .absolute()
                .left(relative(x))
                .top(relative(y))
                .w(relative(width))
                .h(relative(height))
                .bg(cx.theme().overlay.alpha(0.5))
        };

        // 监听剪裁框四角事件
        let listen = |part: FramePart| {
            cx.listener(move |area, event: &MouseDownEvent, _, cx| {
                area.start_frame_drag(part, event, cx);
            })
        };

        let frame = div()
            .absolute()
            .left(relative(left))
            .top(relative(top))
            .w(relative(right - left))
            .h(relative(bottom - top))
            .cursor(CursorStyle::OpenHand)
            .on_mouse_down(MouseButton::Left, listen(FramePart::Body))
            .border_1()
            .border_color(cx.theme().ring)
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .border_1()
                    .border_color(cx.theme().background)
                    .child(div().size_full().border_1().border_color(cx.theme().ring)),
            )
            .children(
                [
                    CropCorner::TopLeft,
                    CropCorner::TopRight,
                    CropCorner::BottomLeft,
                    CropCorner::BottomRight,
                ]
                .map(|corner| {
                    Self::corner_handle(corner, cx.theme().background, cx.theme().ring)
                        .on_mouse_down(MouseButton::Left, listen(FramePart::Corner(corner)))
                }),
            );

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
            .when(zoom > 1.0, |image| image.cursor(CursorStyle::OpenHand))
            .bg(cx.theme().background)
            .child(img(cropper_state.path.clone()).absolute().size_full())
            .child(self.render_selection(cx))
            .child(self.drag_events(cx))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|area, event: &MouseDownEvent, _, cx| {
                    let view_model = area.view_model.read(cx);
                    if view_model.image_zoom() == 1.0 {
                        return;
                    }

                    area.drag_start_position = Some(DragStartPosition {
                        mouse_position: event.position,
                        target: DragTarget::Image {
                            origin: view_model.relative_image_origin_position(),
                        },
                    })
                }),
            )
    }

    fn start_frame_drag(
        &mut self,
        part: FramePart,
        event: &MouseDownEvent,
        cx: &mut Context<Self>,
    ) {
        let view_model = self.view_model.read(cx);

        if event.modifiers.alt && view_model.image_zoom() > 1.0 {
            return;
        }

        let cropper_state = view_model.cropper_state();

        let target = match part {
            FramePart::Body => {
                let (x, y) = cropper_state.center;

                DragTarget::CropFrame {
                    center: Point::new(x, y),
                }
            }
            FramePart::Corner(corner) => DragTarget::CropCorner {
                corner,
                current_zoom: cropper_state.zoom,
            },
        };

        self.drag_start_position = Some(DragStartPosition {
            mouse_position: event.position,
            target,
        });

        cx.stop_propagation();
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
