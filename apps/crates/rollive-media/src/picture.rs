use std::fmt::Debug;

use super::plane_rows::PlaneRows;
#[cfg(target_os = "macos")]
use crate::native_surface::NativeSurface;

/// An encoder-ready picture whose planes are read where they already live, in the plane order
/// of its format.
pub trait Picture: Send + Sync + Debug {
    fn size(&self) -> (u32, u32);

    /// Plane `index`, whose rows carry `row` meaningful bytes each.
    fn plane(&self, index: usize, row: usize) -> Option<PlaneRows<'_>>;

    /// The GPU-shareable surface holding the planes, for encoders that read it directly.
    #[cfg(target_os = "macos")]
    fn surface(&self) -> Option<&NativeSurface> {
        None
    }
}
