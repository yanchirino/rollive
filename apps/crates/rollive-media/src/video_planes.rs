use super::picture::Picture;
use super::plane_rows::PlaneRows;

/// An encoder-ready picture: each plane's rows packed tight, in the plane order of its format.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct VideoPlanes {
    pub width: u32,
    pub height: u32,
    pub planes: Vec<Vec<u8>>,
}

impl Picture for VideoPlanes {
    fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    fn plane(&self, index: usize, row: usize) -> Option<PlaneRows<'_>> {
        self.planes
            .get(index)
            .map(|data| PlaneRows { data, stride: row })
    }
}
