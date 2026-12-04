#![allow(
    unsafe_code,
    reason = "libav's hardware device API has no safe binding; every pointer is owned here"
)]

use std::ptr;

use ffmpeg_next::ffi;
use ffmpeg_next::format::Pixel;
use ffmpeg_next::{Codec, codec, frame};

#[cfg(target_os = "macos")]
const DEVICE: ffi::AVHWDeviceType = ffi::AVHWDeviceType::AV_HWDEVICE_TYPE_VIDEOTOOLBOX;
#[cfg(target_os = "windows")]
const DEVICE: ffi::AVHWDeviceType = ffi::AVHWDeviceType::AV_HWDEVICE_TYPE_D3D11VA;
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
const DEVICE: ffi::AVHWDeviceType = ffi::AVHWDeviceType::AV_HWDEVICE_TYPE_VAAPI;

/// The system's hardware video decoder attached to one codec context. Frames it decodes live on
/// the GPU and are downloaded before conversion.
#[derive(Debug)]
pub struct HwDecode {
    device: *mut ffi::AVBufferRef,
    format: Pixel,
}

impl HwDecode {
    /// Attaches the hardware decoder to `context` before it opens; `None` when the codec or the
    /// system has none, which leaves decoding in software.
    pub fn attach(context: &mut codec::context::Context, codec: Codec) -> Option<Self> {
        let format = hardware_format(codec)?;
        let mut device = ptr::null_mut();
        // SAFETY: `device` receives a new reference that `Drop` releases.
        let created = unsafe {
            ffi::av_hwdevice_ctx_create(&raw mut device, DEVICE, ptr::null(), ptr::null_mut(), 0)
        };
        if created < 0 || device.is_null() {
            return None;
        }
        // SAFETY: the context is not open yet and takes its own reference to the device.
        unsafe {
            (*context.as_mut_ptr()).hw_device_ctx = ffi::av_buffer_ref(device);
        }
        Some(Self { device, format })
    }

    /// The frame in system memory: downloaded when it lives on the GPU, as it is otherwise.
    pub fn download(&self, decoded: frame::Video) -> Option<frame::Video> {
        if decoded.format() != self.format {
            return Some(decoded);
        }
        let mut software = frame::Video::empty();
        // SAFETY: both frames are valid; the destination is allocated by the transfer.
        let copied = unsafe {
            ffi::av_hwframe_transfer_data(software.as_mut_ptr(), decoded.as_ptr(), 0) >= 0
                && ffi::av_frame_copy_props(software.as_mut_ptr(), decoded.as_ptr()) >= 0
        };
        copied.then_some(software)
    }
}

fn hardware_format(codec: Codec) -> Option<Pixel> {
    let method = ffi::AV_CODEC_HW_CONFIG_METHOD_HW_DEVICE_CTX as i32;
    (0..)
        .map_while(|index| {
            // SAFETY: libav returns null past the last configuration.
            let config = unsafe { ffi::avcodec_get_hw_config(codec.as_ptr(), index) };
            // SAFETY: non-null configurations are static tables owned by libav.
            (!config.is_null()).then(|| unsafe { *config })
        })
        .find(|config| config.methods & method != 0 && config.device_type == DEVICE)
        .map(|config| Pixel::from(config.pix_fmt))
}

impl Drop for HwDecode {
    fn drop(&mut self) {
        // SAFETY: releases the reference `attach` created.
        unsafe { ffi::av_buffer_unref(&raw mut self.device) };
    }
}
