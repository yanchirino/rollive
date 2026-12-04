use std::sync::Arc;

use rollive_media::Picture;

use crate::encoding::PictureKey;

/// A picture bound to the encoders of its key; one of another size cannot be made.
#[derive(Debug, Clone)]
pub struct KeyedPicture {
    pub(super) key: PictureKey,
    pub(super) picture: Arc<dyn Picture>,
}

impl KeyedPicture {
    pub fn new(key: PictureKey, picture: impl Picture + 'static) -> Option<Self> {
        (picture.size() == key.size).then(|| Self {
            key,
            picture: Arc::new(picture),
        })
    }

    pub fn key(&self) -> PictureKey {
        self.key
    }
}
