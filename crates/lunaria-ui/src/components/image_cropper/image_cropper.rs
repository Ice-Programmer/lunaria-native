use crate::components::custom_notification::Notification;
use crate::components::image_cropper::image_cropper_state::ImageCropperState;
use crate::components::image_cropper::image_cropper_window;
use anyhow::Result;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, Icon, IconName, WindowExt, v_flex};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use lunaria_i18n::{i18n_text, keys};
use rfd::AsyncFileDialog;
use std::path::{Path, PathBuf};

pub struct ImageProps {
    pub ratio: (u32, u32),
    pub height: f32,
}

pub struct ImageCropper {
    props: ImageProps,
    confirmed_crop_state: Option<ImageCropperState>,
}

impl ImageCropper {
    pub fn new(props: ImageProps) -> Self {
        Self {
            props,
            confirmed_crop_state: None,
        }
    }

    pub fn has_image(&self) -> bool {
        self.confirmed_crop_state.is_some()
    }

    pub fn save_png(&self, path: &Path) -> Result<bool> {
        let Some(crop) = &self.confirmed_crop_state else {
            return Ok(false);
        };

        crop.save_png(path)?;

        Ok(true)
    }

    fn edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // 已存在裁剪图片
        if let Some(crop) = &self.confirmed_crop_state {
            image_cropper_window::open(crop.clone(), window, cx);
            return;
        }

        let ratio = self.props.ratio;
        let image_choose_dialog = Self::choose_image(window);

        // 未存在裁剪图片
        cx.spawn_in(window, async move |this, cx| {
            // 获取图片地址
            let Some(path) = image_choose_dialog.await else {
                return;
            };

            let image_cropper_state_result = cx
                .background_executor()
                .spawn(async move { ImageCropperState::new(&path, ratio) })
                .await;

            let _ = this.update_in(cx, |_, window, cx| match image_cropper_state_result {
                Ok(crop_state) => image_cropper_window::open(crop_state, window, cx),
                Err(error) => window.push_notification(Notification::error(error.to_string()), cx),
            });
        })
        .detach();
    }

    /// choose_image 选择图片系统
    fn choose_image(window: &mut Window) -> impl Future<Output = Option<PathBuf>> + use<> {
        let dialog = AsyncFileDialog::new()
            .set_parent(window)
            .add_filter("PNG / JPEG", &["png", "jpg", "jpeg"]);

        async move {
            let file = dialog.pick_file().await?;
            Some(file.path().to_path_buf())
        }
    }

    pub fn confirm_crop(&mut self, crop: ImageCropperState, cx: &mut Context<Self>) {
        let preview_id = crop.preview.id;

        if let Some(previous) = self.confirmed_crop_state.replace(crop) {
            // 重新裁剪同一张图时复用预览，换图时释放旧纹理
            if previous.preview.id != preview_id {
                cx.drop_image(previous.preview, None);
            }
        } else {
            // 首次确认时注册一次，组件销毁时释放当前预览
            cx.on_release(|this, cx| {
                if let Some(crop) = this.confirmed_crop_state.take() {
                    cx.drop_image(crop.preview, None);
                }
            })
            .detach();
        }

        cx.notify();
    }

    pub fn confirmed_crop(&self) -> Option<ImageCropperState> {
        self.confirmed_crop_state.clone()
    }
}

impl Render for ImageCropper {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (rw, rh) = self.props.ratio;
        let height = self.props.height;
        let width = height * rw as f32 / rh as f32;

        let content = match &self.confirmed_crop_state {
            Some(cropper_state) => div()
                .relative()
                .size_full()
                .overflow_hidden()
                .child(cropper_state.picture(0.0, 0.0, (width, height))),

            None => v_flex()
                .items_center()
                .gap_1()
                .text_color(cx.theme().muted_foreground)
                .child(Icon::new(IconName::Plus))
                .child(div().text_xs().child(i18n_text!(
                    keys::common::image_cropper::UPLOAD_IMAGE,
                    "上传图片"
                ))),
        };

        v_flex().items_center().gap_1().child(
            Button::new("avatar-entry")
                .outline()
                .w(px(width))
                .h(px(width))
                .p_0()
                .on_click(cx.listener(|this, _, window, cx| this.edit(window, cx)))
                .child(content),
        )
    }
}
