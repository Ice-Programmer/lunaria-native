use anyhow::{Result, bail, ensure};
use gpui_kit::{Img, ObjectFit, RenderImage, Styled, StyledImage, img, px};
use image::imageops::FilterType;
use image::{DynamicImage, Frame, ImageDecoder, ImageFormat, ImageReader};
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Clone)]
pub struct ImageCropperState {
    pub path: PathBuf,
    // 原图用于裁剪和导出
    image: Arc<DynamicImage>,
    // 裁剪区、缩略图和头像共用一张预览图
    pub(super) preview: Arc<RenderImage>,
    // cropper width & height
    pub ratio: (u32, u32),
    pub center: (f32, f32),
    pub zoom: f32,
}

/// 图片处理
impl ImageCropperState {
    const OUTPUT_EDGE: f32 = 512.;
    const MAX_PREVIEW_EDGE: u32 = 2048;

    pub fn new(path: &Path, ratio: (u32, u32)) -> Result<Self> {
        let (rw, rh) = ratio;

        ensure!(rw > 0 && rh > 0, "ratio width and height must be positive");

        let reader = ImageReader::open(path)?.with_guessed_format()?;
        if !matches!(reader.format(), Some(ImageFormat::Png | ImageFormat::Jpeg)) {
            bail!("image format must be PNG or JPEG");
        };

        let mut image_decorder = reader.into_decoder()?;
        let orientation = image_decorder.orientation()?;
        let mut image = DynamicImage::from_decoder(image_decorder)?;
        image.apply_orientation(orientation);

        if image.width() == 0 || image.height() == 0 {
            bail!("image dimensions must be greater than 0");
        }

        let center = (image.width() as f32 / 2., image.height() as f32 / 2.);
        let preview = Self::create_preview(&image);

        Ok(Self {
            path: path.to_path_buf(),
            image: Arc::new(image),
            preview,
            ratio,
            center,
            zoom: 1.25,
        })
    }

    /// 只缩小大图，裁剪坐标仍按原图计算
    fn create_preview(image: &DynamicImage) -> Arc<RenderImage> {
        let max_edge = Self::MAX_PREVIEW_EDGE;
        let mut pixels = if image.width().max(image.height()) > max_edge {
            image.thumbnail(max_edge, max_edge).into_rgba8()
        } else {
            image.to_rgba8()
        };

        // GPUI 使用 BGRA，交换红蓝通道
        for pixel in pixels.chunks_exact_mut(4) {
            pixel.swap(0, 2);
        }

        Arc::new(RenderImage::new([Frame::new(pixels)]))
    }

    pub(super) fn render_preview(&self) -> Img {
        img(self.preview.clone()).object_fit(ObjectFit::Fill)
    }

    /// 原图的 width & height
    pub fn image_size(&self) -> (u32, u32) {
        (self.image.width(), self.image.height())
    }

    /// 在 width x height 的容器内，按 ratio 的宽高比计算能放下的最大尺寸
    pub fn fit(ratio: (u32, u32), image_width: f32, image_heigt: f32) -> (f32, f32) {
        let ratio_width = ratio.0.max(1) as f32;
        let ratio_height = ratio.1.max(1) as f32;

        // 计算出缩放比例 -> 计算 1 unit = X 像素
        // unit 要选 高度和宽度 比例最小的一方
        let unit = (image_width / ratio_width).min(image_heigt / ratio_height);

        (ratio_width * unit, ratio_height * unit)
    }

    /// 计算当前裁剪框覆盖了「原图」多少像素
    /// 例如 1200 x 800 按照 ratio(1, 1) 取 800 x 800，若放大 2 倍取 400 x 400
    pub fn crop_size(&self) -> (u32, u32) {
        let image_width = self.image.width();
        let image_height = self.image.height();

        // 1. 计算出按照 ratio 原图最大尺寸
        let (width, height) = Self::fit(self.ratio, image_width as f32, image_height as f32);

        // 2. 根据当前缩放 zoom 计算画面大小
        let width = (width / self.zoom) as u32;
        let height = (height / self.zoom) as u32;

        // 3. 返回真实像素点 [1, 原图尺寸]
        (width.clamp(1, image_width), height.clamp(1, image_height))
    }

    /// 计算新的 crop center 中心，保证 crop 框不会超出图片边框
    fn clamp_center(&mut self) {
        let (origin_width_center, origin_height_center) = self.center;
        let (crop_width, crop_height) = self.crop_size();

        // 计算裁剪框的中心点
        let crop_half_w = crop_width as f32 / 2.0;
        let crop_half_h = crop_height as f32 / 2.0;

        self.center = (
            origin_width_center.clamp(crop_half_w, self.image.width() as f32 - crop_half_w),
            origin_height_center.clamp(crop_half_h, self.image.height() as f32 - crop_half_h),
        );
    }

    /// 将裁剪框中心移动到原图 (x, y) 位置
    pub fn move_crop_center_to(&mut self, x: f32, y: f32) {
        self.center = (x, y);
        self.clamp_center();
    }

    pub fn zoom_by(&mut self, step: f32) {
        // 最大放 4 倍
        self.zoom = (self.zoom + step).clamp(1.0, 4.0);

        // 计算新的裁剪框中心
        self.clamp_center()
    }

    ///  返回图中裁剪框位置 (left, top, width, height)
    pub fn rect(&self) -> (u32, u32, u32, u32) {
        let (image_width, image_height) = self.image_size();
        let (width, height) = self.crop_size();

        let x = (self.center.0 - width as f32 / 2.0).round() as u32;
        let y = (self.center.1 - height as f32 / 2.0).round() as u32;

        (
            x.min(image_width - width),
            y.min(image_height - height),
            width,
            height,
        )
    }

    /// 将原图缩放到合适比例，移动到内容正好对齐裁剪框
    pub fn picture(&self, left: f32, top: f32, frame: (f32, f32)) -> Img {
        let (x, y, w, h) = self.rect();

        // 水平方向缩放比例
        let scale_x = frame.0 / w as f32;
        let scale_y = frame.1 / h as f32;

        self.render_preview()
            .absolute()
            .left(px(left - x as f32 * scale_x))
            .top(px(top - y as f32 * scale_y))
            .w(px(self.image.width() as f32 * scale_x))
            .h(px(self.image.height() as f32 * scale_y))
    }

    fn cropped_image(&self) -> DynamicImage {
        let (x, y, width, height) = self.rect();
        let (out_width, out_height) = Self::fit(self.ratio, Self::OUTPUT_EDGE, Self::OUTPUT_EDGE);

        self.image.crop_imm(x, y, width, height).resize_exact(
            out_width.round() as u32,
            out_height.round() as u32,
            FilterType::Lanczos3,
        )
    }

    pub fn image_bytes(&self) -> Result<Vec<u8>> {
        let mut output = Cursor::new(Vec::new());
        self.cropped_image()
            .write_to(&mut output, ImageFormat::Png)?;

        Ok(output.into_inner())
    }

    pub fn save_png(&self, target: &Path) -> Result<()> {
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
        };

        self.cropped_image()
            .save_with_format(target, ImageFormat::Png)?;

        Ok(())
    }
}
