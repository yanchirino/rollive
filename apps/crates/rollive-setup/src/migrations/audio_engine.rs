use serde_json::{Value, json};

use super::walkers::{fill, filters};

pub fn audio_engine(value: &mut Value) {
    audio_filter_settings(value);
    recorded_tracks(value);
}

/// Recordings used to hold every track up to the highest one a source fed; keep that set now that
/// the tracks are picked explicitly and sources feed all of them by default.
fn recorded_tracks(value: &mut Value) {
    let highest = value
        .pointer("/audio/sources")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .filter_map(|(_, audio)| audio.get("tracks").and_then(Value::as_u64))
        .map(|tracks| 64 - tracks.leading_zeros())
        .max()
        .unwrap_or(0)
        .max(1);
    if let Some(recording) = value.get_mut("recording").and_then(Value::as_object_mut) {
        recording.insert("tracks".into(), ((1_u64 << highest) - 1).into());
    }
}

/// Audio filters gained settings: the gate's single threshold becomes its close threshold with the
/// open one 6 dB above, the compressor's makeup becomes its output gain, and the rest start from
/// the values saved filters already sounded like.
fn audio_filter_settings(value: &mut Value) {
    const GATE_HYSTERESIS_DB: f64 = 6.0;
    for kind in filters(value) {
        match kind.get("type").and_then(Value::as_str) {
            Some("noiseGate") => {
                let close = kind
                    .remove("thresholdDb")
                    .and_then(|t| t.as_f64())
                    .unwrap_or(-32.0);
                kind.insert("closeThresholdDb".into(), close.into());
                kind.insert(
                    "openThresholdDb".into(),
                    (close + GATE_HYSTERESIS_DB).into(),
                );
                fill(kind, &json!({"holdMs": 200.0}));
            }
            Some("compressor") => {
                let gain = kind.remove("makeupDb").unwrap_or_else(|| 0.0.into());
                kind.insert("outputGainDb".into(), gain);
                fill(kind, &json!({"sidechain": null}));
            }
            Some("expander") => fill(
                kind,
                &json!({"preset": "expander", "outputGainDb": 0.0, "detector": "rms"}),
            ),
            Some("noiseSuppression") => fill(
                kind,
                &json!({"method": "rnNoise", "suppressLevelDb": -30.0, "intensity": 1.0}),
            ),
            Some("bassBoost") => fill(
                kind,
                &json!({"thresholdDb": -30.0, "ratio": 8.0, "attackMs": 5.0, "releaseMs": 120.0,
                        "makeupDb": 18.0}),
            ),
            _ => {}
        }
    }
}
