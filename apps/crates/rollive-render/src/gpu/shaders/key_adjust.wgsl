// `adjust` holds opacity, contrast gain, brightness and gamma exponent.
fn key_adjust(c: vec4<f32>, adjust: vec4<f32>) -> vec4<f32> {
    let rgb = pow(max(c.rgb, vec3<f32>(0.0)), vec3<f32>(adjust.w)) * adjust.y + adjust.z;
    return vec4<f32>(rgb, c.a);
}
