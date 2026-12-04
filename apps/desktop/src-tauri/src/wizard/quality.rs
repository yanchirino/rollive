/// Streaming ladder, best first: (height, fps, minimum kbps for clean H.264).
pub const LADDER: [(u32, u32, u32); 7] = [
    (1440, 60, 9000),
    (1440, 30, 6500),
    (1080, 60, 6000),
    (1080, 30, 4500),
    (720, 60, 4500),
    (720, 30, 3000),
    (480, 30, 1500),
];

/// Recordings get twice the streaming bitrate: they are edited and re-encoded later.
pub const RECORD_FACTOR: u32 = 2;
/// Share of the measured upload a stream may use, leaving room for spikes.
pub const UPLOAD_HEADROOM_PERCENT: u32 = 75;
/// x264 at 1440p60 is too heavy for a live CPU encode.
pub const SOFTWARE_MAX_HEIGHT: u32 = 1080;
