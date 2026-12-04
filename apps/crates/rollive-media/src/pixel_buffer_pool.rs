#![allow(unsafe_code, reason = "FFI to the Core Video buffer pool")]

use std::ptr::NonNull;

use objc2_core_foundation::{CFBoolean, CFDictionary, CFNumber, CFRetained, CFString, CFType};
use objc2_core_video::{
    CVPixelBuffer, CVPixelBufferPool, kCVPixelBufferBytesPerRowAlignmentKey,
    kCVPixelBufferHeightKey, kCVPixelBufferIOSurfacePropertiesKey,
    kCVPixelBufferMetalCompatibilityKey, kCVPixelBufferPixelFormatTypeKey,
    kCVPixelBufferPoolAllocationThresholdKey, kCVPixelBufferWidthKey, kCVReturnSuccess,
};

use crate::retained_pixel_buffer::RetainedPixelBuffer;
use crate::surface_format::SurfaceFormat;

/// Buffers alive at once: frames being drawn, waiting for the GPU, queued for encoders and held
/// by a hardware encoder until compressed, several frames at 4K. Past it a frame is skipped
/// rather than another buffer allocated.
const MAX_BUFFERS: i32 = 16;
/// The SIMD alignment libav expects of rows read in place.
const ROW_ALIGNMENT: i32 = 64;

/// IOSurface-backed, Metal-compatible pixel buffers of one size and format, reused once every
/// holder has released them.
pub struct PixelBufferPool {
    pool: CFRetained<CVPixelBufferPool>,
    limit: CFRetained<CFDictionary<CFString, CFNumber>>,
}

// SAFETY: Core Video pools are thread safe and reference counted atomically.
unsafe impl Send for PixelBufferPool {}
// SAFETY: as above.
unsafe impl Sync for PixelBufferPool {}

impl PixelBufferPool {
    /// `None` when Core Video rejects the size or format.
    pub fn new(size: (u32, u32), format: SurfaceFormat) -> Option<Self> {
        let number = |value: u32| i32::try_from(value).ok().map(CFNumber::new_i32);
        let (code, width, height) = (number(format.code())?, number(size.0)?, number(size.1)?);
        let alignment = CFNumber::new_i32(ROW_ALIGNMENT);
        let surface = CFDictionary::<CFString, CFType>::empty();
        // SAFETY: Core Video's attribute keys are immutable statics.
        let keys = unsafe {
            [
                kCVPixelBufferPixelFormatTypeKey,
                kCVPixelBufferWidthKey,
                kCVPixelBufferHeightKey,
                kCVPixelBufferBytesPerRowAlignmentKey,
                kCVPixelBufferIOSurfacePropertiesKey,
                kCVPixelBufferMetalCompatibilityKey,
            ]
        };
        let values: [&CFType; 6] = [
            &code,
            &width,
            &height,
            &alignment,
            &surface,
            CFBoolean::new(true),
        ];
        let attributes = CFDictionary::<CFString, CFType>::from_slices(&keys, &values);
        let mut out = std::ptr::null_mut();
        // SAFETY: `out` is a valid slot and the dictionary holds Core Video attribute types.
        let status = unsafe {
            CVPixelBufferPool::create(
                None,
                None,
                Some(attributes.as_opaque()),
                NonNull::from(&mut out),
            )
        };
        if status != kCVReturnSuccess {
            return None;
        }
        // SAFETY: a successful create hands over a +1 reference.
        let pool = unsafe { CFRetained::from_raw(NonNull::new(out)?) };
        // SAFETY: as for the keys above.
        let threshold = unsafe { kCVPixelBufferPoolAllocationThresholdKey };
        let limit = CFDictionary::from_slices(&[threshold], &[&*CFNumber::new_i32(MAX_BUFFERS)]);
        Some(Self { pool, limit })
    }

    /// A buffer no one else holds, or `None` when `MAX_BUFFERS` are all still held.
    pub fn buffer(&self) -> Option<RetainedPixelBuffer> {
        let mut out: *mut CVPixelBuffer = std::ptr::null_mut();
        // SAFETY: `out` is a valid slot and the dictionary holds a pool attribute.
        let status = unsafe {
            CVPixelBufferPool::create_pixel_buffer_with_aux_attributes(
                None,
                &self.pool,
                Some(self.limit.as_opaque()),
                NonNull::from(&mut out),
            )
        };
        if status != kCVReturnSuccess {
            return None;
        }
        // SAFETY: a successful create hands over a +1 reference.
        let buffer = unsafe { CFRetained::from_raw(NonNull::new(out)?) };
        RetainedPixelBuffer::new(&buffer)
    }
}

impl std::fmt::Debug for PixelBufferPool {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("PixelBufferPool")
    }
}
