use crate::components::image_cropper::image_cropper_state::ImageCropperState;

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
}
