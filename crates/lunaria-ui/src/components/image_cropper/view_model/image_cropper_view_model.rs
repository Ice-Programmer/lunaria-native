use crate::components::image_cropper::image_cropper_state::ImageCropperState;
use gpui_kit::{Context, Point};

pub struct ImageCropperViewModel {
    cropper_state: ImageCropperState,
    image_zoom: f32,
    // 图片左上角相对预览区的位置
    image_origin_position: Point<f32>,
}

impl ImageCropperViewModel {
    pub const ZOOM_STEP: f32 = 0.25;
    pub const MAX_IMAGE_ZOOM: f32 = 4.0;

    pub fn new(cropper_state: ImageCropperState) -> Self {
        Self {
            cropper_state,
            image_zoom: 1.0,
            image_origin_position: Point::new(0.0, 0.0),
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
}
