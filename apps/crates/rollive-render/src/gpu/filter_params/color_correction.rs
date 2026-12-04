use bytemuck::{Pod, Zeroable};
use rollive_scene::FilterKind;

use super::super::filter_shader::FilterShader;
use super::curves::{contrast_factor, gamma_exponent};
use super::filter_pass::FilterPass;
use super::packed_color::linear_rgb;

type Matrix = [[f32; 4]; 4];

const IDENTITY: Matrix = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];
/// BT.601 luma weights the saturation matrix pivots on.
const LUMA_601: [f32; 3] = [0.299, 0.587, 0.114];
/// 1 / √3: the hue rotation turns around the grey axis.
const GREY_AXIS: f32 = 0.577_35;

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct Uniforms {
    /// Contrast, brightness, saturation, hue with opacity, then the multiply and add colours, as
    /// rows of a row-vector transform; WGSL reads the rows as columns and computes `matrix * rgba`.
    matrix: Matrix,
    gamma: [f32; 4],
}

pub fn pass(kind: &FilterKind, size: (u32, u32)) -> Option<FilterPass> {
    let FilterKind::ColorCorrection {
        gamma,
        contrast,
        brightness,
        saturation,
        hue_shift,
        opacity,
        multiply,
        add,
    } = *kind
    else {
        return None;
    };
    let c = contrast_factor(contrast);
    let mut lift = IDENTITY;
    lift[3] = [brightness, brightness, brightness, 1.0];
    let mut tint = scale(linear_rgb(multiply));
    let [r, g, b] = linear_rgb(add);
    tint[3] = [r, g, b, 1.0];
    let matrix = [
        lift,
        saturate(saturation + 1.0),
        hue(hue_shift, opacity),
        tint,
    ]
    .iter()
    .fold(scale([c, c, c]), |acc, m| product(&acc, m));
    let uniforms = Uniforms {
        matrix,
        gamma: [gamma_exponent(gamma), 0.0, 0.0, 0.0],
    };
    Some(FilterPass::new(
        FilterShader::ColorCorrection,
        &uniforms,
        size,
    ))
}

fn scale([r, g, b]: [f32; 3]) -> Matrix {
    let mut m = IDENTITY;
    m[0][0] = r;
    m[1][1] = g;
    m[2][2] = b;
    m
}

fn saturate(s: f32) -> Matrix {
    let [r, g, b] = LUMA_601.map(|w| (1.0 - s) * w);
    [
        [r + s, r, r, 0.0],
        [g, g + s, g, 0.0],
        [b, b, b + s, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]
}

/// Rotation by `degrees` around the grey axis, built from its quaternion.
fn hue(degrees: f32, opacity: f32) -> Matrix {
    let half = degrees.to_radians() * 0.5;
    let q = GREY_AXIS * half.sin();
    let w = half.cos();
    let diagonal = 2.0 * (0.5 - 2.0 * q * q);
    let plus = 2.0 * (q * q + q * w);
    let minus = 2.0 * (q * q - q * w);
    [
        [diagonal, minus, plus, 0.0],
        [plus, diagonal, minus, 0.0],
        [minus, plus, diagonal, 0.0],
        [0.0, 0.0, 0.0, opacity],
    ]
}

fn product(a: &Matrix, b: &Matrix) -> Matrix {
    let mut out = [[0.0; 4]; 4];
    for (row, a_row) in out.iter_mut().zip(a) {
        for (col, cell) in row.iter_mut().enumerate() {
            *cell = a_row.iter().zip(b).map(|(x, b_row)| x * b_row[col]).sum();
        }
    }
    out
}
