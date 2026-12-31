use qrcode::{Color, EcLevel};
use serde::Serialize;

use crate::error::{AppError, Result};

/// A QR code as rows of dark (1) and light (0) squares, which the UI draws.
#[derive(Debug, Clone, Serialize)]
pub struct QrCode {
    pub size: usize,
    pub squares: String,
}

impl QrCode {
    pub fn new(text: &str) -> Result<Self> {
        // This level still reads with a quarter missing. The logo covers about 5%.
        let code = qrcode::QrCode::with_error_correction_level(text, EcLevel::Q)
            .map_err(AppError::system("create the QR code"))?;
        Ok(Self {
            size: code.width(),
            squares: code
                .to_colors()
                .into_iter()
                .map(|color| if color == Color::Dark { '1' } else { '0' })
                .collect(),
        })
    }
}
