use crate::components::image_cropper::image_cropper::ImageCropper;
use crate::components::image_cropper::image_cropper_editor::ImageCropperEditor;
use crate::components::image_cropper::image_cropper_state::ImageCropperState;
use crate::components::image_cropper::view_model::image_cropper_view_model::ImageCropperViewModel;
use lunaria_i18n::keys;
use crate::i18n_text;
use crate::window::custom_window;
use crate::window::custom_window::WindowConfig;
use gpui_kit::component::TITLE_BAR_HEIGHT;
use gpui_kit::{App, AppContext, Context, Pixels, Size, Window, px, size};

pub(crate) const FOOTER_HEIGHT: Pixels = px(56.);
const MIN_PREVIEW_LONG_EDGE: f32 = 640.0;
const MIN_INITIAL_WINDOW_WIDTH: Pixels = px(320.);

/// 根据原图尺寸和当前显示屏的可用空间，计算 cropper_window 初始宽高
fn calculate_crop_window_size(
    image_size: (u32, u32),
    window: &mut Window,
    cx: &App,
) -> Size<Pixels> {
    // 获取当前显示屏 size
    let current_screen = window
        .display(cx)
        .or_else(|| cx.primary_display())
        .map(|display| display.visible_bounds().size)
        .unwrap_or_else(|| window.viewport_size());

    let (width, height) = (image_size.0 as f32, image_size.1 as f32);

    // 窗口最大只占用屏幕 80%
    let max_width = current_screen.width * 0.8;
    let max_height = current_screen.height * 0.8;

    // 顶部栏高度 +  footer 高度
    let control_height = TITLE_BAR_HEIGHT + FOOTER_HEIGHT;
    // 最大展示高度
    let max_preview_height = (max_height - control_height).max(px(1.));

    // 理想倍率：width.max(height) -> 原图最长边
    // MIN_PREVIEW_LONG_EDGE 是最小展示宽度，如果没有会缩放到这个长度
    let prefered_scale = (MIN_PREVIEW_LONG_EDGE / width.max(height)).max(1.);

    // 计算实际倍率，判断 width / height 谁碰到上限
    let scale = prefered_scale
        .min(f32::from(max_width) / width)
        .min(f32::from(max_preview_height) / height);

    let (preview_width, preview_height) = (px(width * scale), px(height * scale));

    size(
        preview_width
            .min(max_width)
            .max(MIN_INITIAL_WINDOW_WIDTH.min(max_width))
            .round(),
        (preview_height + control_height).min(max_height).round(),
    )
}

pub fn open(crop_state: ImageCropperState, window: &mut Window, cx: &mut Context<ImageCropper>) {
    let window_size = calculate_crop_window_size(crop_state.image_size(), window, cx);
    let avatar_entry = cx.entity();

    custom_window::open(
        cx.entity_id(),
        WindowConfig {
            title: Some(i18n_text!(
                keys::common::image_cropper::CROP_IMAGE,
                "裁剪头像"
            )),
            size: window_size,
            need_minimizable: false,
            need_fps_window: false,
            ..Default::default()
        },
        cx,
        move |_, cx| {
            ImageCropperEditor::new(
                cx.new(|cx| ImageCropperViewModel::new(crop_state, avatar_entry)),
                cx,
            )
        },
    );
}
