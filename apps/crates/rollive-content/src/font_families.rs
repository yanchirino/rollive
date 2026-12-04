use std::collections::BTreeMap;

use cosmic_text::FontSystem;
use cosmic_text::fontdb::{Style, Weight};
use serde::Serialize;

/// An installed font family with the style names its faces offer, as `TextFont` expects them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct FontFamily {
    pub name: String,
    pub styles: Vec<String>,
}

const WEIGHT_NAMES: [(u16, &str); 9] = [
    (100, "Thin"),
    (200, "ExtraLight"),
    (300, "Light"),
    (400, "Regular"),
    (500, "Medium"),
    (600, "SemiBold"),
    (700, "Bold"),
    (800, "ExtraBold"),
    (900, "Black"),
];
const ITALIC: &str = "Italic";
const OBLIQUE: &str = "Oblique";
const REGULAR: &str = "Regular";

/// The style name of a face, e.g. `Bold Italic`; the nearest named weight stands for odd ones.
pub fn style_name(weight: Weight, style: Style) -> String {
    let weight_name = WEIGHT_NAMES
        .iter()
        .min_by_key(|(value, _)| value.abs_diff(weight.0))
        .map_or(REGULAR, |(_, name)| name);
    let slant = match style {
        Style::Normal => None,
        Style::Italic => Some(ITALIC),
        Style::Oblique => Some(OBLIQUE),
    };
    match (weight_name, slant) {
        (name, None) => name.to_owned(),
        (REGULAR, Some(slant)) => slant.to_owned(),
        (name, Some(slant)) => format!("{name} {slant}"),
    }
}

/// Every installed family, sorted by name, with its styles from lightest to heaviest.
pub fn system_font_families() -> Vec<FontFamily> {
    let fonts = FontSystem::new();
    let mut families: BTreeMap<String, Vec<(u16, Style, String)>> = BTreeMap::new();
    for face in fonts.db().faces() {
        let Some((name, _)) = face.families.first() else {
            continue;
        };
        let styles = families.entry(name.clone()).or_default();
        let style = style_name(face.weight, face.style);
        if !styles.iter().any(|(_, _, known)| *known == style) {
            styles.push((face.weight.0, face.style, style));
        }
    }
    families
        .into_iter()
        .map(|(name, mut styles)| {
            styles.sort_by_key(|(weight, style, _)| (*weight, *style != Style::Normal));
            FontFamily {
                name,
                styles: styles.into_iter().map(|(_, _, style)| style).collect(),
            }
        })
        .collect()
}
