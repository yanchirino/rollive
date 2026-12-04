use qrcode::QrCode;
use qrcode::render::svg;

const DATA_URL: &str = "data:image/svg+xml;utf8,";

/// The connection details as a QR code image the webview can show directly.
pub fn connection_qr(url: &str, password: &str) -> Result<String, qrcode::types::QrError> {
    let payload = serde_json::json!({ "url": url, "password": password }).to_string();
    let image = QrCode::new(payload)?
        .render::<svg::Color<'_>>()
        .min_dimensions(200, 200)
        .build();
    Ok(format!("{DATA_URL}{}", image.replace('#', "%23")))
}
