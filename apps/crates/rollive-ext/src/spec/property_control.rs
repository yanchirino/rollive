use serde::{Deserialize, Serialize};

/// How a property is edited; every value reaches the extension as an `f64`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum PropertyControl {
    Number {
        min: f64,
        max: f64,
        step: f64,
        default: f64,
    },
    /// Passed as 0 or 1.
    Toggle { default: bool },
    /// Packed `0xRRGGBBAA`.
    Color { default: u32 },
    /// Passed as the index of the chosen option.
    Choice { options: Vec<String>, default: u32 },
}

impl PropertyControl {
    pub fn default_value(&self) -> f64 {
        match self {
            Self::Number { default, .. } => *default,
            Self::Toggle { default } => f64::from(u8::from(*default)),
            Self::Color { default } | Self::Choice { default, .. } => f64::from(*default),
        }
    }

    /// `value` brought inside what this control allows.
    pub fn clamp(&self, value: f64) -> f64 {
        let value = if value.is_finite() {
            value
        } else {
            self.default_value()
        };
        match self {
            Self::Number { min, max, .. } => value.clamp(*min, *max),
            Self::Toggle { .. } => f64::from(u8::from(value != 0.0)),
            Self::Color { .. } => value.round().clamp(0.0, f64::from(u32::MAX)),
            Self::Choice { options, .. } => {
                let last = options.len().saturating_sub(1);
                value
                    .round()
                    .clamp(0.0, f64::from(u32::try_from(last).unwrap_or(u32::MAX)))
            }
        }
    }

    pub fn is_valid(&self) -> bool {
        match self {
            Self::Number {
                min,
                max,
                step,
                default,
            } => {
                [min, max, step, default].iter().all(|v| v.is_finite())
                    && min <= max
                    && *step > 0.0
                    && (min..=max).contains(&default)
            }
            Self::Choice { options, default } => {
                usize::try_from(*default).is_ok_and(|index| index < options.len())
            }
            Self::Toggle { .. } | Self::Color { .. } => true,
        }
    }
}
