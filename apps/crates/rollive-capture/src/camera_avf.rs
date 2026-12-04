#![allow(unsafe_code)]

use std::panic::AssertUnwindSafe;

use std::ptr::NonNull;

use block2::RcBlock;
use dispatch2::DispatchQueue;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject};
use objc2::{AllocAnyThread, DefinedClass, define_class, msg_send};
use objc2_av_foundation::{
    AVCaptureAudioDataOutput, AVCaptureAudioDataOutputSampleBufferDelegate, AVCaptureConnection,
    AVCaptureDevice, AVCaptureDeviceDiscoverySession, AVCaptureDeviceFormat, AVCaptureDeviceInput,
    AVCaptureDevicePosition, AVCaptureDeviceTypeBuiltInWideAngleCamera,
    AVCaptureDeviceTypeContinuityCamera, AVCaptureDeviceTypeDeskViewCamera,
    AVCaptureDeviceTypeExternal, AVCaptureDeviceWasDisconnectedNotification, AVCaptureOutput,
    AVCaptureSession, AVCaptureSessionPreset, AVCaptureSessionPreset320x240,
    AVCaptureSessionPreset352x288, AVCaptureSessionPreset640x480, AVCaptureSessionPreset960x540,
    AVCaptureSessionPreset1280x720, AVCaptureSessionPreset1920x1080,
    AVCaptureSessionPreset3840x2160, AVCaptureSessionPresetHigh, AVCaptureSessionPresetLow,
    AVCaptureSessionPresetMedium, AVCaptureVideoDataOutput,
    AVCaptureVideoDataOutputSampleBufferDelegate, AVMediaTypeAudio, AVMediaTypeMuxed,
    AVMediaTypeVideo,
};
use objc2_core_media::{CMSampleBuffer, CMTime, CMVideoFormatDescriptionGetDimensions};
use objc2_core_video::{
    kCVPixelBufferPixelFormatTypeKey, kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange,
};
use objc2_foundation::{
    NSArray, NSDictionary, NSNotification, NSNotificationCenter, NSNumber, NSObject,
    NSObjectProtocol, NSString,
};
use rollive_media::units::AUDIO_RATE;
use rollive_media::{Frame, VideoFrame, pixel_buffer_frame};
use rollive_scene::{CameraFormat, SessionPreset};

use crate::STEREO;
use crate::audio_buffer::AudioBuffer;
use crate::camera_formats::CameraFormats;
use crate::camera_info::CameraInfo;
use crate::camera_mode::{CameraMode, best_first};
use crate::capture_failure::CaptureFailure;
use crate::error::CaptureError;
use crate::frame_slot::FrameSlot;

const QUEUE_LABEL: &str = "rollive.camera";
const AUDIO_QUEUE_LABEL: &str = "rollive.camera.audio";
const AUDIO_SECONDS: u32 = 1;
/// `kAudioFormatLinearPCM` ('lpcm').
const LINEAR_PCM: u32 = 0x6C70_636D;
/// `AVFormatIDKey`, `AVLinearPCMIsFloatKey`, `AVLinearPCMBitDepthKey`,
/// `AVLinearPCMIsNonInterleaved`, `AVSampleRateKey`, `AVNumberOfChannelsKey`: their values are
/// their own names, and `AVFAudio` would be pulled in only to name them.
const AUDIO_KEYS: [&str; 6] = [
    "AVFormatIDKey",
    "AVLinearPCMIsFloatKey",
    "AVLinearPCMBitDepthKey",
    "AVLinearPCMIsNonInterleaved",
    "AVSampleRateKey",
    "AVNumberOfChannelsKey",
];

define_class!(
    // SAFETY: NSObject has no subclassing requirements and `Delegate` does not implement Drop.
    #[unsafe(super(NSObject))]
    #[name = "RolliveCameraDelegate"]
    #[ivars = FrameSlot]
    struct Delegate;

    unsafe impl NSObjectProtocol for Delegate {}

    unsafe impl AVCaptureVideoDataOutputSampleBufferDelegate for Delegate {
        #[unsafe(method(captureOutput:didOutputSampleBuffer:fromConnection:))]
        fn did_output(
            &self,
            _output: &AVCaptureOutput,
            buffer: &CMSampleBuffer,
            _connection: &AVCaptureConnection,
        ) {
            if let Some(frame) = to_frame(buffer) {
                self.ivars().put(frame);
            }
        }
    }
);

define_class!(
    // SAFETY: NSObject has no subclassing requirements and `AudioDelegate` does not implement Drop.
    #[unsafe(super(NSObject))]
    #[name = "RolliveCameraAudioDelegate"]
    #[ivars = AudioBuffer]
    struct AudioDelegate;

    unsafe impl NSObjectProtocol for AudioDelegate {}

    unsafe impl AVCaptureAudioDataOutputSampleBufferDelegate for AudioDelegate {
        #[unsafe(method(captureOutput:didOutputSampleBuffer:fromConnection:))]
        fn did_output(
            &self,
            _output: &AVCaptureOutput,
            buffer: &CMSampleBuffer,
            _connection: &AVCaptureConnection,
        ) {
            if let Some(samples) = to_samples(buffer) {
                self.ivars().push(&samples);
            }
        }
    }
);

impl AudioDelegate {
    fn new(buffer: AudioBuffer) -> Retained<Self> {
        let this = Self::alloc().set_ivars(buffer);
        unsafe { msg_send![super(this), init] }
    }
}

/// Interleaved float samples of one audio sample buffer, in the format `audio_settings` asked for.
fn to_samples(buffer: &CMSampleBuffer) -> Option<Vec<f32>> {
    let block = unsafe { buffer.data_buffer() }?;
    let length = unsafe { block.data_length() };
    let mut bytes = vec![0_u8; length];
    let copied =
        unsafe { block.copy_data_bytes(0, length, NonNull::new(bytes.as_mut_ptr().cast())?) };
    (copied == 0).then(|| {
        bytes
            .as_chunks::<4>()
            .0
            .iter()
            .map(|b| f32::from_ne_bytes(*b))
            .collect()
    })
}

/// The camera's own sound: capture cards and cameras that carry audio in the same device.
struct CameraAudio {
    buffer: AudioBuffer,
    _output: Retained<AVCaptureAudioDataOutput>,
    _delegate: Retained<AudioDelegate>,
}

/// Linear PCM float, interleaved stereo at 48 kHz, the mixer's own format.
fn audio_settings() -> Retained<NSDictionary<NSString, AnyObject>> {
    let keys = AUDIO_KEYS.map(NSString::from_str);
    let values: [Retained<NSNumber>; 6] = [
        NSNumber::new_u32(LINEAR_PCM),
        NSNumber::new_bool(true),
        NSNumber::new_u32(32),
        NSNumber::new_bool(false),
        NSNumber::new_f64(f64::from(AUDIO_RATE)),
        NSNumber::new_u32(u32::from(STEREO)),
    ];
    let keys: Vec<&NSString> = keys.iter().map(|k| &**k).collect();
    let values: Vec<&AnyObject> = values
        .iter()
        .map(|v| AsRef::<AnyObject>::as_ref(&**v))
        .collect();
    NSDictionary::from_slices(&keys, &values)
}

fn add_audio(session: &AVCaptureSession, device: &AVCaptureDevice) -> Option<CameraAudio> {
    let carries_audio = unsafe {
        [AVMediaTypeAudio, AVMediaTypeMuxed]
            .into_iter()
            .flatten()
            .any(|kind| device.hasMediaType(kind))
    };
    if !carries_audio {
        return None;
    }
    let buffer = AudioBuffer::new(STEREO, AUDIO_RATE, AUDIO_SECONDS);
    let delegate = AudioDelegate::new(buffer.clone());
    unsafe {
        let output = AVCaptureAudioDataOutput::new();
        output.setAudioSettings(Some(&audio_settings()));
        let queue = DispatchQueue::new(AUDIO_QUEUE_LABEL, None);
        output.setSampleBufferDelegate_queue(
            Some(ProtocolObject::from_ref(&*delegate)),
            Some(&queue),
        );
        if !session.canAddOutput(&output) {
            return None;
        }
        session.addOutput(&output);
        Some(CameraAudio {
            buffer,
            _output: output,
            _delegate: delegate,
        })
    }
}

impl Delegate {
    fn new(slot: FrameSlot) -> Retained<Self> {
        let this = Self::alloc().set_ivars(slot);
        unsafe { msg_send![super(this), init] }
    }
}

/// Stops the capture session on drop.
pub struct CameraSession {
    session: Retained<AVCaptureSession>,
    _output: Retained<AVCaptureVideoDataOutput>,
    _delegate: Retained<Delegate>,
    unplugged: Retained<ProtocolObject<dyn NSObjectProtocol>>,
    audio: Option<CameraAudio>,
}

impl CameraSession {
    /// The camera's own sound, when the device carries audio.
    pub fn audio(&self) -> Option<AudioBuffer> {
        self.audio.as_ref().map(|audio| audio.buffer.clone())
    }
}

// SAFETY: AVCaptureSession may be started and stopped from any thread; frames reach the delegate
// on its own dispatch queue and only touch the thread-safe `FrameSlot`.
unsafe impl Send for CameraSession {}

impl std::fmt::Debug for CameraSession {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("CameraSession")
    }
}

impl Drop for CameraSession {
    fn drop(&mut self) {
        unsafe {
            NSNotificationCenter::defaultCenter()
                .removeObserver(AsRef::<AnyObject>::as_ref(&*self.unplugged));
            self.session.stopRunning();
        }
    }
}

fn to_frame(buffer: &CMSampleBuffer) -> Option<VideoFrame> {
    let image = unsafe { buffer.image_buffer() }?;
    pixel_buffer_frame(&image)
}

fn devices() -> Retained<NSArray<AVCaptureDevice>> {
    unsafe {
        let types = NSArray::from_slice(&[
            AVCaptureDeviceTypeBuiltInWideAngleCamera,
            AVCaptureDeviceTypeExternal,
            AVCaptureDeviceTypeContinuityCamera,
            AVCaptureDeviceTypeDeskViewCamera,
        ]);
        AVCaptureDeviceDiscoverySession::discoverySessionWithDeviceTypes_mediaType_position(
            &types,
            AVMediaTypeVideo,
            AVCaptureDevicePosition::Unspecified,
        )
        .devices()
    }
}

/// Cameras by `AVFoundation` unique id, which survives reconnections and renames.
#[allow(
    clippy::unnecessary_wraps,
    reason = "same signature as the other platforms' backend"
)]
pub fn cameras() -> Result<Vec<CameraInfo>, CaptureError> {
    Ok(devices()
        .iter()
        .map(|d| unsafe {
            CameraInfo {
                id: d.uniqueID().to_string(),
                name: d.localizedName().to_string(),
            }
        })
        .collect())
}

fn device(camera: &CameraInfo) -> Result<Retained<AVCaptureDevice>, CaptureError> {
    unsafe { AVCaptureDevice::deviceWithUniqueID(&NSString::from_str(&camera.id)) }
        .ok_or_else(|| CaptureError::NotFound(camera.id.clone()))
}

fn preset_name(preset: SessionPreset) -> &'static AVCaptureSessionPreset {
    unsafe {
        match preset {
            SessionPreset::Low => AVCaptureSessionPresetLow,
            SessionPreset::Medium => AVCaptureSessionPresetMedium,
            SessionPreset::High => AVCaptureSessionPresetHigh,
            SessionPreset::Res320x240 => AVCaptureSessionPreset320x240,
            SessionPreset::Res352x288 => AVCaptureSessionPreset352x288,
            SessionPreset::Res640x480 => AVCaptureSessionPreset640x480,
            SessionPreset::Res960x540 => AVCaptureSessionPreset960x540,
            SessionPreset::Res1280x720 => AVCaptureSessionPreset1280x720,
            SessionPreset::Res1920x1080 => AVCaptureSessionPreset1920x1080,
            SessionPreset::Res3840x2160 => AVCaptureSessionPreset3840x2160,
        }
    }
}

fn dimensions(format: &AVCaptureDeviceFormat) -> (u32, u32) {
    let size = unsafe { CMVideoFormatDescriptionGetDimensions(&format.formatDescription()) };
    let pixels = |v: i32| u32::try_from(v).unwrap_or(0);
    (pixels(size.width), pixels(size.height))
}

/// Each declared frame rate range as one mode, at its top rate with the frame duration for it.
fn modes(device: &AVCaptureDevice) -> Vec<(Retained<AVCaptureDeviceFormat>, CameraMode, CMTime)> {
    unsafe { device.formats() }
        .iter()
        .flat_map(|format| {
            let (width, height) = dimensions(&format);
            unsafe { format.videoSupportedFrameRateRanges() }
                .iter()
                .map(|range| unsafe {
                    let fps = range.maxFrameRate().round().clamp(0.0, f64::from(u32::MAX));
                    #[allow(
                        clippy::cast_possible_truncation,
                        clippy::cast_sign_loss,
                        reason = "rounded and clamped to the u32 range just above"
                    )]
                    let fps = fps as u32;
                    let mode = CameraMode { width, height, fps };
                    (format.clone(), mode, range.minFrameDuration())
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

pub fn formats(camera: &CameraInfo) -> Result<CameraFormats, CaptureError> {
    let device = device(camera)?;
    let presets = SessionPreset::ALL
        .into_iter()
        .filter(|p| unsafe { device.supportsAVCaptureSessionPreset(preset_name(*p)) })
        .collect();
    let modes = best_first(
        modes(&device)
            .into_iter()
            .map(|(_, mode, _)| mode)
            .collect(),
    );
    Ok(CameraFormats { presets, modes })
}

fn apply_preset(session: &AVCaptureSession, preset: SessionPreset) {
    let name = preset_name(preset);
    unsafe {
        if session.canSetSessionPreset(name) {
            session.setSessionPreset(name);
        }
    }
}

/// Sets one exact device mode; a mode the camera no longer offers falls back to the default
/// preset so the source keeps showing the camera.
fn apply_mode(
    session: &AVCaptureSession,
    device: &AVCaptureDevice,
    wanted: CameraMode,
) -> Result<(), CaptureError> {
    let Some((format, _, duration)) = modes(device).into_iter().find(|(_, m, _)| *m == wanted)
    else {
        apply_preset(session, SessionPreset::default());
        return Ok(());
    };
    unsafe {
        device
            .lockForConfiguration()
            .map_err(|e| CaptureError::backend(e.localizedDescription()))?;
        device.setActiveFormat(&format);
        device.setActiveVideoMinFrameDuration(duration);
        device.setActiveVideoMaxFrameDuration(duration);
        device.unlockForConfiguration();
    }
    Ok(())
}

/// Clears the picture and reports the camera gone when it is unplugged, so the capture is reopened
/// once the same device returns instead of freezing on its last frame.
fn watch_unplug(
    device: &AVCaptureDevice,
    slot: FrameSlot,
) -> Retained<ProtocolObject<dyn NSObjectProtocol>> {
    let block = RcBlock::new(move |_: NonNull<NSNotification>| {
        slot.put(Frame::solid(0).into());
        slot.fail(CaptureFailure::Disconnected);
    });
    unsafe {
        NSNotificationCenter::defaultCenter().addObserverForName_object_queue_usingBlock(
            Some(AVCaptureDeviceWasDisconnectedNotification),
            Some(AsRef::<AnyObject>::as_ref(device)),
            None,
            &block,
        )
    }
}

fn open(
    device: &AVCaptureDevice,
    format: CameraFormat,
    buffering: bool,
    delegate: Retained<Delegate>,
    slot: FrameSlot,
) -> Result<CameraSession, CaptureError> {
    unsafe {
        let input = AVCaptureDeviceInput::deviceInputWithDevice_error(device)
            .map_err(|e| CaptureError::backend(e.localizedDescription()))?;
        let output = AVCaptureVideoDataOutput::new();
        // CFString and NSString are toll-free bridged.
        let key: &NSString = &*std::ptr::from_ref(kCVPixelBufferPixelFormatTypeKey).cast();
        // Cameras deliver 4:2:0 natively; the GPU converts it, so nothing is converted twice.
        let nv12 = NSNumber::new_u32(kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange);
        let settings = NSDictionary::<NSString, AnyObject>::from_slices(&[key], &[&*nv12]);
        output.setVideoSettings(Some(&settings));
        output.setAlwaysDiscardsLateVideoFrames(!buffering);
        let queue = DispatchQueue::new(QUEUE_LABEL, None);
        output.setSampleBufferDelegate_queue(
            Some(ProtocolObject::from_ref(&*delegate)),
            Some(&queue),
        );
        let session = AVCaptureSession::new();
        session.beginConfiguration();
        if !session.canAddInput(&input) || !session.canAddOutput(&output) {
            session.commitConfiguration();
            return Err(CaptureError::backend("camera input or output rejected"));
        }
        session.addInput(&input);
        session.addOutput(&output);
        let audio = add_audio(&session, device);
        session.commitConfiguration();
        match format {
            CameraFormat::Preset { preset } => {
                apply_preset(&session, preset);
                session.startRunning();
            }
            // Starting the session reapplies its preset over any active format set before.
            CameraFormat::Mode { width, height, fps } => {
                session.startRunning();
                apply_mode(&session, device, CameraMode { width, height, fps })?;
            }
        }
        Ok(CameraSession {
            session,
            _output: output,
            _delegate: delegate,
            unplugged: watch_unplug(device, slot),
            audio,
        })
    }
}

/// Opens `camera` with `format`; frames go to `slot`. Objective-C exceptions raised by the
/// device become errors instead of aborting the app.
pub fn start(
    camera: &CameraInfo,
    format: CameraFormat,
    buffering: bool,
    slot: FrameSlot,
) -> Result<CameraSession, CaptureError> {
    let device = device(camera)?;
    let delegate = Delegate::new(slot.clone());
    objc2::exception::catch(AssertUnwindSafe(|| {
        open(&device, format, buffering, delegate, slot)
    }))
    .map_err(|e| CaptureError::backend(e.map_or_else(String::new, |e| format!("{e:?}"))))?
}
