use super::image_cropper_state::ImageCropperState;
use crate::components::image_cropper::components::image_cropper_area::ImageCropperArea;
use crate::components::image_cropper::components::image_cropper_footer::ImageCropperFooter;
use crate::components::image_cropper::view_model::image_cropper_view_model::ImageCropperViewModel;
use gpui_kit::base::v_flex;
use gpui_kit::{AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Window};

pub struct ImageCropperEditor {
    cropper_area: Entity<ImageCropperArea>,
    cropper_footer: Entity<ImageCropperFooter>,
}

impl ImageCropperEditor {
    pub fn new(state: ImageCropperState, cx: &mut Context<Self>) -> Self {
        let view_model = cx.new(|_| ImageCropperViewModel::new(state));

        Self {
            cropper_area: cx.new(|cx| ImageCropperArea::new(view_model.clone(), cx)),
            cropper_footer: cx.new(|cx| ImageCropperFooter::new(view_model, cx)),
        }
    }
}

impl Render for ImageCropperEditor {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .size_full()
            .child(self.cropper_area.clone())
            .child(self.cropper_footer.clone())
    }
}
