use gpui_kit::{Image, ImageFormat, Img, img};
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

type ImageKey = (usize, usize);

static IMAGE_CACHE: LazyLock<Mutex<HashMap<ImageKey, Arc<Image>>>> = LazyLock::new(Mutex::default);

pub struct CacheImage {}

impl CacheImage {
    pub fn img(bytes: &'static [u8]) -> Img {
        img(Self::load_image(bytes))
    }

    pub fn load_image(bytes: &'static [u8]) -> Arc<Image> {
        let key = (bytes.as_ptr().addr(), bytes.len());

        let mut cache = IMAGE_CACHE.lock().unwrap_or_else(|e| e.into_inner());

        let image = cache
            .entry(key)
            .or_insert_with(|| Arc::new(Image::from_bytes(ImageFormat::Png, bytes.to_vec())));

        Arc::clone(image)
    }
}
