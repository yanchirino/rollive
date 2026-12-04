/// A microphone or interface input; `id` is what an audio input source stores.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct AudioDeviceInfo {
    pub id: String,
    pub name: String,
}
