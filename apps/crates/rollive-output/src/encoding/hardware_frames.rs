#![allow(
    unsafe_code,
    reason = "libav's hardware frame API has no safe binding; every pointer is owned here"
)]

use std::ffi::c_void;
use std::ptr;
use std::sync::Arc;

use ffmpeg_next::ffi::{self, AV_BUFFER_FLAG_READONLY};
use ffmpeg_next::{encoder, format, frame};
use rollive_media::{NativeSurface, Picture};
use rollive_setup::VideoEncoderSettings;

use super::borrowed_frame::release;
use super::color_tags::ColorTags;
use super::encoder_settings::EncoderSettings;

const DEVICE: ffi::AVHWDeviceType = ffi::AVHWDeviceType::AV_HWDEVICE_TYPE_VIDEOTOOLBOX;
const SURFACE: ffi::AVPixelFormat = ffi::AVPixelFormat::AV_PIX_FMT_VIDEOTOOLBOX;
/// Where libav keeps the `CVPixelBuffer` of a VideoToolbox frame.
const SURFACE_PLANE: usize = 3;
/// libav buffers must not be empty, though this one only carries a handle.
const HANDLE_BYTES: usize = size_of::<*const c_void>();

/// A VideoToolbox device and frame pool an encoder opens on, so it takes pictures as the
/// IOSurface-backed `CVPixelBuffer`s they were drawn into.
#[allow(missing_debug_implementations, reason = "libav contexts are not Debug")]
pub struct HardwareFrames {
    frames: *mut ffi::AVBufferRef,
}

impl HardwareFrames {
    /// The device and pool for `settings` when its encoder reads surfaces: VideoToolbox's, in a
    /// layout surfaces carry.
    pub fn for_encoder(settings: &EncoderSettings) -> Option<Self> {
        let reads = matches!(
            settings.encoder,
            VideoEncoderSettings::VideoToolbox(_) | VideoEncoderSettings::ProRes(_)
        );
        if !reads || !settings.color.fits_surface() {
            return None;
        }
        let software = ColorTags::of(&settings.color).pixel;
        Self::new(software, (settings.width, settings.height))
    }

    /// `None` when the system has no VideoToolbox device or it rejects `software` at `size`.
    fn new(software: format::Pixel, size: (u32, u32)) -> Option<Self> {
        let width = i32::try_from(size.0).ok()?;
        let height = i32::try_from(size.1).ok()?;
        let mut device = ptr::null_mut();
        // SAFETY: `device` receives a new reference, released once the frame pool holds its own.
        let created = unsafe {
            ffi::av_hwdevice_ctx_create(&raw mut device, DEVICE, ptr::null(), ptr::null_mut(), 0)
        };
        if created < 0 || device.is_null() {
            return None;
        }
        // SAFETY: the pool takes its own device reference; ours is released right after.
        let mut frames = unsafe { ffi::av_hwframe_ctx_alloc(device) };
        // SAFETY: releases the reference created above.
        unsafe { ffi::av_buffer_unref(&raw mut device) };
        if frames.is_null() {
            return None;
        }
        // SAFETY: a freshly allocated pool is configured before its one-time init.
        let ready = unsafe {
            let context = frames_context(frames);
            (*context).format = SURFACE;
            (*context).sw_format = software.into();
            (*context).width = width;
            (*context).height = height;
            ffi::av_hwframe_ctx_init(frames) >= 0
        };
        if !ready {
            // SAFETY: releases the only reference to the pool.
            unsafe { ffi::av_buffer_unref(&raw mut frames) };
            return None;
        }
        Some(Self { frames })
    }

    /// Points `video`, not yet open, at this device and pool.
    pub fn attach(&self, video: &mut encoder::video::Video) -> bool {
        // SAFETY: the context is not open yet and takes its own references.
        unsafe {
            let context = video.as_mut_ptr();
            let pool = frames_context(self.frames);
            (*context).pix_fmt = SURFACE;
            (*context).sw_pix_fmt = (*pool).sw_format;
            (*context).hw_frames_ctx = ffi::av_buffer_ref(self.frames);
            (*context).hw_device_ctx = ffi::av_buffer_ref((*pool).device_ref);
            !(*context).hw_frames_ctx.is_null() && !(*context).hw_device_ctx.is_null()
        }
    }

    /// `picture`'s surface as a frame the encoder reads in place; the frame keeps the picture
    /// alive until libav drops its last reference. `None` when it has no surface.
    pub fn wrap(&self, picture: &Arc<dyn Picture>) -> Option<frame::Video> {
        let NativeSurface::IoSurface(buffer) = picture.surface()?;
        let (width, height) = picture.size();
        let mut video = frame::Video::empty();
        video.set_format(SURFACE.into());
        video.set_width(width);
        video.set_height(height);
        let handle = ptr::from_ref(buffer.pixel_buffer()).cast_mut().cast::<u8>();
        let owner = Box::into_raw(Box::new(Arc::clone(picture))).cast::<c_void>();
        // SAFETY: the buffer is read-only and owns a picture handle, which retains the pixel
        // buffer, until libav drops it; the frame frees it when it is dropped.
        unsafe {
            let holder = ffi::av_buffer_create(
                handle,
                HANDLE_BYTES,
                Some(release),
                owner,
                AV_BUFFER_FLAG_READONLY,
            );
            if holder.is_null() {
                release(owner, handle);
                return None;
            }
            let raw = video.as_mut_ptr();
            (*raw).buf[0] = holder;
            (*raw).data[SURFACE_PLANE] = handle;
            (*raw).hw_frames_ctx = ffi::av_buffer_ref(self.frames);
        }
        Some(video)
    }

    /// `software` copied into one of the pool's surfaces.
    pub fn upload(&self, software: &frame::Video) -> Option<frame::Video> {
        let mut surface = frame::Video::empty();
        // SAFETY: the pool allocates the destination; both frames are valid.
        let copied = unsafe {
            ffi::av_hwframe_get_buffer(self.frames, surface.as_mut_ptr(), 0) >= 0
                && ffi::av_hwframe_transfer_data(surface.as_mut_ptr(), software.as_ptr(), 0) >= 0
        };
        copied.then_some(surface)
    }
}

/// # Safety
/// `frames` must be a live reference to a hardware frames context.
#[allow(
    clippy::cast_ptr_alignment,
    reason = "libav allocates a frames reference's data as its context"
)]
unsafe fn frames_context(frames: *mut ffi::AVBufferRef) -> *mut ffi::AVHWFramesContext {
    unsafe { (*frames).data.cast() }
}

impl Drop for HardwareFrames {
    fn drop(&mut self) {
        // SAFETY: releases the reference `new` created.
        unsafe { ffi::av_buffer_unref(&raw mut self.frames) };
    }
}
