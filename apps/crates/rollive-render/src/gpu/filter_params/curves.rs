/// Exponent for a gamma setting: negative values brighten, positive darken.
pub fn gamma_exponent(gamma: f32) -> f32 {
    if gamma < 0.0 {
        1.0 - gamma
    } else {
        1.0 / (1.0 + gamma)
    }
}

/// Linear gain for a contrast setting, symmetric around 1 for negative values.
pub fn contrast_factor(contrast: f32) -> f32 {
    if contrast < 0.0 {
        1.0 / (1.0 - contrast)
    } else {
        contrast + 1.0
    }
}
