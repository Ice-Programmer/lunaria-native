use crate::components::image_cropper::image_cropper_state::ImageCropperState;
use gpui_kit::Context;

pub struct ImageCropperViewModel {
    cropper_state: ImageCropperState,
}

impl ImageCropperViewModel {
    pub fn new(cropper_state: ImageCropperState) -> Self {
        Self { cropper_state }
    }

    pub fn cropper_state(&self) -> &ImageCropperState {
        &self.cropper_state
    }

    pub fn move_crop_center_to(&mut self, (x, y): (f32, f32), cx: &mut Context<Self>) {
        self.cropper_state.move_crop_center_to(x, y);

        cx.notify()
    }
}
