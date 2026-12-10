use serde::{Deserialize, Serialize};

/// The greyscale pictures a luma wipe reveals the incoming scene through, darkest first.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "kebab-case")]
pub enum LumaImage {
    BarndoorBotleft,
    BarndoorH,
    BarndoorTopleft,
    BarndoorV,
    BlindsH,
    BoxBotleft,
    BoxBotright,
    BoxTopleft,
    BoxTopright,
    Burst,
    CheckerboardSmall,
    Circles,
    Clock,
    Cloud,
    Curtain,
    Fan,
    Fractal,
    Iris,
    #[default]
    LinearH,
    LinearTopleft,
    LinearTopright,
    LinearV,
    ParallelZigzagH,
    ParallelZigzagV,
    Sinus9,
    Spiral,
    Square,
    Squares,
    Stripes,
    StripsH,
    StripsV,
    Watercolor,
    ZigzagH,
    ZigzagV,
}
