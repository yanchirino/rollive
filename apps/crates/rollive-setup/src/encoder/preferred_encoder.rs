use super::encoder_id::EncoderId;

const HARDWARE_PREFERENCE: [EncoderId; 5] = [
    EncoderId::VideoToolboxH264,
    EncoderId::NvencH264,
    EncoderId::QsvH264,
    EncoderId::AmfH264,
    EncoderId::VaapiH264,
];

/// The first hardware H.264 encoder among `available`, or x264 when there is none.
pub fn preferred_encoder(available: &[EncoderId]) -> EncoderId {
    HARDWARE_PREFERENCE
        .into_iter()
        .find(|id| available.contains(id))
        .unwrap_or(EncoderId::X264)
}
