use cosmic_text::{
    Attrs, Buffer, Family, FontSystem, Metrics, Shaping, Style, SwashCache, SwashContent, Weight,
};
use rollive_media::Frame;
use rollive_media::units::{BYTES_PER_PIXEL, OPAQUE};
use rollive_scene::{DEFAULT_FONT_FACE, TextSettings};

use crate::error::ContentError;

const LINE_HEIGHT: f32 = 1.25;
const BLACK: [u8; 3] = [0, 0, 0];
const SANS_SERIF: &str = "Sans Serif";
/// Every neighbour two pixels away, each drawn as a black copy beneath the text.
const OUTLINE_OFFSETS: [(i32, i32); 8] = [
    (-2, 0),
    (-2, -2),
    (0, -2),
    (2, -2),
    (2, 0),
    (2, 2),
    (0, 2),
    (-2, 2),
];
const OUTLINE_INSET: i32 = 2;
const SHADOW_OFFSET: i32 = 4;
const ONE_EFFECT_MARGIN: u32 = 4;
const BOTH_EFFECTS_MARGIN: u32 = 6;
const COVERAGE_THRESHOLD: u8 = 128;
const FULL_OPACITY: (u8, u8) = (OPAQUE, OPAQUE);

/// A glyph's coverage placed on the canvas, with its own box for the vertical gradient.
struct Glyph {
    left: i32,
    top: i32,
    width: u32,
    height: u32,
    coverage: Vec<u8>,
    colour: Option<Vec<u8>>,
}

/// Rasterizes text with system fonts; keep one per thread, font discovery is slow.
#[allow(missing_debug_implementations, reason = "font database is not Debug")]
pub struct TextRenderer {
    fonts: FontSystem,
    cache: SwashCache,
}

impl TextRenderer {
    pub fn new() -> Self {
        Self {
            fonts: FontSystem::new(),
            cache: SwashCache::new(),
        }
    }

    /// Renders `text` with `settings`' font, gradient and effects. The picture is the laid-out
    /// text (or the custom width) plus 4 px for an outline or a shadow and 6 px for both.
    pub fn render(&mut self, text: &str, settings: &TextSettings) -> Result<Frame, ContentError> {
        let size = settings.font.size.max(1.0);
        let mut buffer = Buffer::new(&mut self.fonts, Metrics::new(size, size * LINE_HEIGHT));
        let wrap = settings.wrap_width();
        #[allow(clippy::cast_precision_loss, reason = "widths up to 4096")]
        buffer.set_size(wrap.filter(|_| settings.word_wrap).map(|w| w as f32), None);
        let face = if settings.font.face.is_empty() {
            DEFAULT_FONT_FACE
        } else {
            settings.font.face.as_str()
        };
        let family = if face == SANS_SERIF {
            Family::SansSerif
        } else {
            Family::Name(face)
        };
        let (weight, style) = parse_style(&settings.font.style);
        let attrs = Attrs::new().family(family).weight(weight).style(style);
        buffer.set_text(text, &attrs, Shaping::Advanced, None);
        buffer.shape_until_scroll(&mut self.fonts, false);
        let (text_w, text_h) = buffer
            .layout_runs()
            .fold((0.0_f32, 0.0_f32), |(w, h), run| {
                (w.max(run.line_w), h.max(run.line_top + run.line_height))
            });
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let (text_w, text_h) = (text_w.ceil() as u32, text_h.ceil() as u32);
        if text_w == 0 || text_h == 0 {
            return Err(ContentError::EmptyText);
        }
        let margin = match (settings.outline, settings.drop_shadow) {
            (true, true) => BOTH_EFFECTS_MARGIN,
            (true, false) | (false, true) => ONE_EFFECT_MARGIN,
            (false, false) => 0,
        };
        let width = wrap.unwrap_or(text_w) + margin;
        let height = text_h + margin;
        let inset = if settings.outline { OUTLINE_INSET } else { 0 };
        let glyphs = self.glyphs(&buffer, inset, settings.antialiasing);
        let mut canvas = Canvas {
            width,
            height,
            rgba: vec![0; width as usize * height as usize * BYTES_PER_PIXEL],
        };
        if settings.outline {
            for (dx, dy) in OUTLINE_OFFSETS {
                canvas.paint(&glyphs, (dx, dy), &|_| BLACK, FULL_OPACITY, false);
            }
        }
        if settings.drop_shadow {
            canvas.paint(
                &glyphs,
                (SHADOW_OFFSET, SHADOW_OFFSET),
                &|_| BLACK,
                FULL_OPACITY,
                false,
            );
        }
        let [top, bottom] = [settings.color1, settings.color2].map(u32::to_be_bytes);
        let gradient = |t: f32| -> [u8; 3] {
            std::array::from_fn(|c| {
                let mixed = f32::from(top[c]) + (f32::from(bottom[c]) - f32::from(top[c])) * t;
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                let byte = mixed.round().clamp(0.0, 255.0) as u8;
                byte
            })
        };
        canvas.paint(&glyphs, (0, 0), &gradient, (top[3], bottom[3]), true);
        Ok(Frame {
            width,
            height,
            rgba: canvas.rgba,
        })
    }

    fn glyphs(&mut self, buffer: &Buffer, inset: i32, antialiasing: bool) -> Vec<Glyph> {
        let mut glyphs = Vec::new();
        for run in buffer.layout_runs() {
            for glyph in run.glyphs {
                let physical = glyph.physical((0.0, run.line_y), 1.0);
                let Some(image) = self.cache.get_image(&mut self.fonts, physical.cache_key) else {
                    continue;
                };
                let (width, height) = (image.placement.width, image.placement.height);
                let pixels = width as usize * height as usize;
                let (coverage, colour) = match image.content {
                    SwashContent::Mask => (image.data.clone(), None),
                    SwashContent::SubpixelMask => (
                        image.data.as_chunks::<4>().0.iter().map(|p| p[3]).collect(),
                        None,
                    ),
                    SwashContent::Color => (
                        image.data.as_chunks::<4>().0.iter().map(|p| p[3]).collect(),
                        Some(image.data.clone()),
                    ),
                };
                if coverage.len() < pixels {
                    continue;
                }
                let coverage = if antialiasing {
                    coverage
                } else {
                    coverage
                        .into_iter()
                        .map(|a| if a >= COVERAGE_THRESHOLD { u8::MAX } else { 0 })
                        .collect()
                };
                glyphs.push(Glyph {
                    left: physical.x + image.placement.left + inset,
                    top: physical.y - image.placement.top + inset,
                    width,
                    height,
                    coverage,
                    colour,
                });
            }
        }
        glyphs
    }
}

struct Canvas {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

impl Canvas {
    /// Draws every glyph at `offset`, tinted and faded from top to bottom of its own box by
    /// `colour` and `alpha`; colour glyphs keep their colours unless `keep_colour_glyphs` is off.
    fn paint(
        &mut self,
        glyphs: &[Glyph],
        offset: (i32, i32),
        colour: &dyn Fn(f32) -> [u8; 3],
        alpha: (u8, u8),
        keep_colour_glyphs: bool,
    ) {
        for glyph in glyphs {
            for row in 0..glyph.height {
                #[allow(clippy::cast_precision_loss, reason = "glyph heights are small")]
                let t = if glyph.height > 1 {
                    row as f32 / (glyph.height - 1) as f32
                } else {
                    0.0
                };
                let tint = colour(t);
                let opacity = f32::from(alpha.0) + (f32::from(alpha.1) - f32::from(alpha.0)) * t;
                let Ok(y) = u32::try_from(glyph.top + offset.1 + i32::try_from(row).unwrap_or(0))
                else {
                    continue;
                };
                if y >= self.height {
                    continue;
                }
                for column in 0..glyph.width {
                    let index = (row * glyph.width + column) as usize;
                    let coverage = f32::from(glyph.coverage[index]) * opacity / 255.0;
                    let Ok(x) =
                        u32::try_from(glyph.left + offset.0 + i32::try_from(column).unwrap_or(0))
                    else {
                        continue;
                    };
                    if x >= self.width || coverage <= 0.0 {
                        continue;
                    }
                    let rgb = match (&glyph.colour, keep_colour_glyphs) {
                        (Some(colour), true) => {
                            let at = index * BYTES_PER_PIXEL;
                            [colour[at], colour[at + 1], colour[at + 2]]
                        }
                        _ => tint,
                    };
                    let at = (y as usize * self.width as usize + x as usize) * BYTES_PER_PIXEL;
                    blend(&mut self.rgba[at..at + BYTES_PER_PIXEL], rgb, coverage);
                }
            }
        }
    }
}

/// Straight-alpha `rgb` at `coverage` (0–255) over the pixel.
fn blend(pixel: &mut [u8], rgb: [u8; 3], coverage: f32) {
    let top = coverage / 255.0;
    let under = f32::from(pixel[3]) / 255.0 * (1.0 - top);
    let alpha = top + under;
    if alpha <= 0.0 {
        return;
    }
    for c in 0..3 {
        let mixed = (f32::from(rgb[c]) * top + f32::from(pixel[c]) * under) / alpha;
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let byte = mixed.round().clamp(0.0, 255.0) as u8;
        pixel[c] = byte;
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let byte = (alpha * 255.0).round().clamp(0.0, 255.0) as u8;
    pixel[3] = byte;
}

/// Weight and slant named in a style such as `Bold Italic` or `Light`.
fn parse_style(style: &str) -> (Weight, Style) {
    let words: Vec<String> = style
        .split_whitespace()
        .map(str::to_ascii_lowercase)
        .collect();
    let has = |name: &str| words.iter().any(|w| w == name);
    let weight = [
        ("thin", Weight::THIN),
        ("extralight", Weight::EXTRA_LIGHT),
        ("light", Weight::LIGHT),
        ("medium", Weight::MEDIUM),
        ("semibold", Weight::SEMIBOLD),
        ("bold", Weight::BOLD),
        ("extrabold", Weight::EXTRA_BOLD),
        ("black", Weight::BLACK),
    ]
    .into_iter()
    .find(|(name, _)| has(name))
    .map_or(Weight::NORMAL, |(_, weight)| weight);
    let style = if has("italic") {
        Style::Italic
    } else if has("oblique") {
        Style::Oblique
    } else {
        Style::Normal
    };
    (weight, style)
}

impl Default for TextRenderer {
    fn default() -> Self {
        Self::new()
    }
}
