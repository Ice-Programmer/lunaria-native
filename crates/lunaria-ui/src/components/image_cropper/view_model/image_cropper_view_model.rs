use crate::components::image_cropper::image_cropper::ImageCropper;
use crate::components::image_cropper::image_cropper_state::ImageCropperState;
use gpui_kit::{Context, Entity, Point};

pub struct ImageCropperViewModel {
    cropper_state: ImageCropperState,
    image_zoom: f32,
    // 图片左上角相对预览区的位置
    image_origin_position: Point<f32>,
    avatar_entry: Entity<ImageCropper>,
}

impl ImageCropperViewModel {
    pub const ZOOM_STEP: f32 = 0.25;
    pub const MAX_IMAGE_ZOOM: f32 = 4.0;

    pub fn new(cropper_state: ImageCropperState, avatar_entry: Entity<ImageCropper>) -> Self {
        Self {
            cropper_state,
            image_zoom: 1.0,
            image_origin_position: Point::new(0.0, 0.0),
            avatar_entry,
        }
    }

    pub fn cropper_state(&self) -> &ImageCropperState {
        &self.cropper_state
    }

    pub fn image_zoom(&self) -> f32 {
        self.image_zoom
    }

    pub fn relative_image_origin_position(&self) -> Point<f32> {
        self.image_origin_position
    }

    pub fn confrim(&self, cx: &mut Context<Self>) {
        let cropper_state = self.cropper_state().clone();
        self.avatar_entry.update(cx, |entry, cx| {
            entry.confirm_crop(cropper_state, cx);
        })
    }

    pub fn move_crop_center_to(&mut self, (x, y): (f32, f32), cx: &mut Context<Self>) {
        let (width, height) = self.cropper_state.image_size();
        let (_, _, crop_width, crop_height) = self.cropper_state.rect();

        // 限制裁剪框中心在单个方向上的位置，让框的两端都留在预览区内
        let clamp_to_view = |value: f32, origin: f32, image_length: u32, crop_length: u32| {
            // 把预览区长度换算成原图像素 （例如原图 1000px，图片放大 2 倍，预览框宽度为 500px）
            let preview_length = image_length as f32 / self.image_zoom;
            let half_crop = crop_length as f32 / 2.0;

            // 计算最小最大能拖动多少距离
            let min = (0.0 - origin) * preview_length + half_crop;
            let max = (1.0 - origin) * preview_length - half_crop;

            // 极小图片放大后，可见范围可能比最小裁剪宽度还小，此时将中心固定在 min
            value.clamp(min, max.max(min))
        };

        let x = clamp_to_view(x, self.image_origin_position.x, width, crop_width);
        let y = clamp_to_view(y, self.image_origin_position.y, height, crop_height);

        self.cropper_state.move_crop_center_to(x, y);

        cx.notify()
    }

    // 计算图片能缩小到的最低倍率
    pub fn min_image_zoom(&self) -> f32 {
        let cropper_state = &self.cropper_state;
        let (width, height) = cropper_state.image_size();
        let (center_x, center_y) = cropper_state.center;

        // 算出整个原图能取出来的最大选区
        let (max_width, max_height) =
            ImageCropperState::fit(cropper_state.ratio, width as f32, height as f32);

        // 计算距离中心，哪天边会先碰到
        let available_width = 2.0 * center_x.min(width as f32 - center_x);
        let available_height = 2.0 * center_y.min(height as f32 - center_y);

        // 选区宽度 = max_width / ratio
        // 选区高度 = max_height / ratio
        let min_crop_zoom = (max_width / available_width).max(max_height / available_height);

        // 最低为 100%，最高为当前倍率；等于当前倍率时，表示已经不能再缩小
        (self.image_zoom * (min_crop_zoom / cropper_state.zoom)).clamp(1.0, self.image_zoom)
    }

    pub fn zoom_image_by(&mut self, step: f32, cx: &mut Context<Self>) {
        let previous_zoom = self.image_zoom;
        let next_zoom = (previous_zoom + step).clamp(self.min_image_zoom(), Self::MAX_IMAGE_ZOOM);

        if next_zoom == previous_zoom {
            return;
        }

        let (width, height) = self.cropper_state.image_size();
        let (center_x, center_y) = self.cropper_state.center;

        // 以裁剪框中心为锚点，酸楚缩放后图片左上角的位置
        let anchor = Point::new(center_x / width as f32, center_y / height as f32);
        let target_origin = self.image_origin_position + anchor * (previous_zoom - next_zoom);

        let min_origin = 1.0 - next_zoom;
        let origin = Point::new(
            target_origin.x.clamp(min_origin, 0.0),
            target_origin.y.clamp(min_origin, 0.0),
        );

        self.cropper_state.zoom = (self.cropper_state.zoom / previous_zoom) * next_zoom;

        // 如果图片在边界远点偏差换算成原图像素
        if origin != target_origin {
            let correction = (target_origin - origin) / next_zoom;
            self.cropper_state.move_crop_center_to(
                center_x + correction.x * width as f32,
                center_y + correction.y * height as f32,
            )
        }

        self.image_zoom = next_zoom;
        self.image_origin_position = origin;

        cx.notify();
    }

    pub fn drag_image_to(&mut self, target: Point<f32>, cx: &mut Context<Self>) {
        let zoom = self.image_zoom;
        if zoom <= 1.0 {
            return;
        }

        // 图片碰到预览区边缘时停止，避免拖到空白外面
        let origin = Point::new(
            target.x.clamp(1.0 - zoom, 0.0),
            target.y.clamp(1.0 - zoom, 0.0),
        );

        // 用实际移动距离反推原图选区，拖到边缘后停住
        let delta = (self.image_origin_position - origin) / zoom;
        let (width, height) = self.cropper_state.image_size();
        let (x, y) = self.cropper_state.center;

        self.image_origin_position = origin;
        self.cropper_state
            .move_crop_center_to(x + delta.x * width as f32, y + delta.y * height as f32);

        cx.notify();
    }

    pub fn resize_crop_from_corner(
        &mut self,
        direction: Point<f32>,
        current_zoom: f32,
        delta: Point<f32>,
        cx: &mut Context<Self>,
    ) {
        const MIN_FRAME_FRACTION: f32 = 0.25;

        let cropper_state = &mut self.cropper_state;

        // 取出当前选区的对角，后面用它计算新中心
        let (x, y, crop_width, crop_height) = cropper_state.rect();

        let anchor = Point::new(
            if direction.x < 0.0 { x + crop_width } else { x } as f32,
            if direction.y < 0.0 {
                y + crop_height
            } else {
                y
            } as f32,
        );

        // 获取指定宽高比能放进整张原图的最大选区
        let (image_width, image_height) = cropper_state.image_size();
        let (fit_width, fit_height) =
            ImageCropperState::fit(cropper_state.ratio, image_width as f32, image_height as f32);

        let dx = direction.x * fit_width / current_zoom;
        let dy = direction.y * fit_height / current_zoom;

        // 获取鼠标延对角线的位移，让宽、高共用一个缩放比例
        let drag_scale = 1.0 + (delta.x * dx + delta.y * dy) / (dx * dx + dy * dy);

        // 沿一个轴计算，从固定角刀可见图片边缘还有多少原图像素
        let available_length = |fixed_anchor: f32, origin: f32, length: u32, sign: f32| {
            // 向右或向下拖拽，取预览区末端 1
            // 向左或向上拖拽，取起点 0
            let view_edge = if sign > 0.0 { 1.0 } else { 0.0 };

            let image_edge = (view_edge - origin) / self.image_zoom * length as f32;

            (image_edge - fixed_anchor) * sign
        };

        let room_x = available_length(
            anchor.x,
            self.image_origin_position.x,
            image_width,
            direction.x,
        );

        let room_y = available_length(
            anchor.y,
            self.image_origin_position.y,
            image_height,
            direction.y,
        );

        let max_scale = (room_x / dx.abs()).min(room_y / dy.abs());
        if max_scale <= 0.0 {
            return;
        }

        let min_scale = (MIN_FRAME_FRACTION * current_zoom / self.image_zoom)
            .min(1.0)
            .min(max_scale);

        // 空间不足时，图片边界优先
        let scale = drag_scale.clamp(min_scale, max_scale);

        // 选区宽度 = 适配宽度 / 选区倍率
        // 倍率为 1 时，选区已经达到原图容纳的最大尺寸
        let next_zoom = (current_zoom / scale).max(1.0);

        // 拖到边界之后接着移动鼠标
        if next_zoom == cropper_state.zoom {
            return;
        }

        cropper_state.zoom = next_zoom;

        // 使用最终裁剪时实际采用的整数宽高，防止连续拖动时对角发生像素偏移
        let (new_width, new_height) = cropper_state.crop_size();

        cropper_state.move_crop_center_to(
            anchor.x + direction.x * new_width as f32 / 2.0,
            anchor.y + direction.y * new_height as f32 / 2.0,
        );

        cx.notify();
    }
}
