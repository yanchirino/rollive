macro_rules! app_events {
    ($($(#[doc = $doc:tt])* $variant:ident => $name:tt,)*) => {
        /// Every event the backend emits to the webview; `name` is the wire string.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        #[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, repr(enum = name)))]
        pub enum AppEvent {
            $(
                $(#[doc = $doc])*
                #[cfg_attr(feature = "ts", ts(rename = $name))]
                $variant,
            )*
        }

        impl AppEvent {
            pub const fn name(self) -> &'static str {
                match self {
                    $(Self::$variant => $name,)*
                }
            }
        }
    };
}

app_events! {
    /// The setup changed outside the webview, e.g. from a remote panel.
    SetupChanged => "setup-changed",
    AudioLevels => "audio-levels",
    ChatUpdate => "chat-update",
    /// The featured chat message queue whenever it changes.
    FeaturedUpdate => "featured-update",
    GuestsRoom => "guests-room",
    GuestChat => "guest-chat",
    RecordingStatus => "recording-status",
    StreamingStatus => "streaming-status",
    SourceSizes => "source-sizes",
    /// Ids of sources whose capture carries sound.
    CaptureAudio => "capture-audio",
    /// Ids of sources whose capture the system stopped.
    CaptureState => "capture-state",
    /// `true` while the system refuses screen captures.
    ScreenDenied => "screen-denied",
    /// `true` when a scene transition starts and `false` when it ends.
    TransitionState => "transition-state",
    /// Ids of the stingers that cannot be read, whenever that list changes.
    StingerState => "stinger-state",
    /// Every media source's and slideshow's `MediaStatus` while any of them changes.
    MediaStatus => "media-status",
}
