#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-3.0-or-later
// SigmaOS-qrencode - QR Code Generator component
// Real QR encoding (byte mode, Reed-Solomon ECC, masking, format info)
// via the qrcode crate; SigmaOS-native component's qrencode package.

use std::fmt;

// ============================================================================
// QR CODE STRUCTURE
// ============================================================================

/// QR code error correction levels
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCorrection {
    /// ~7% recovery
    Low,
    /// ~15% recovery
    Medium,
    /// ~25% recovery (default)
    Quartile,
    /// ~30% recovery
    High,
}

impl ErrorCorrection {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Low => "L",
            Self::Medium => "M",
            Self::Quartile => "Q",
            Self::High => "H",
        }
    }

    fn to_qrcode(self) -> qrcode::EcLevel {
        match self {
            Self::Low => qrcode::EcLevel::L,
            Self::Medium => qrcode::EcLevel::M,
            Self::Quartile => qrcode::EcLevel::Q,
            Self::High => qrcode::EcLevel::H,
        }
    }
}

/// QR code versions (1-40, determines size)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QrVersion(pub u8);

impl QrVersion {
    /// Modules per side for a version
    pub fn size(&self) -> usize {
        17 + (self.0 as usize * 4)
    }
}

/// QR code symbol
#[derive(Debug, Clone)]
pub struct QrCode {
    /// Version (1-40)
    pub version: QrVersion,
    /// Error correction level
    pub error_correction: ErrorCorrection,
    /// Modules matrix (true = dark)
    pub modules: Vec<Vec<bool>>,
    /// Original data
    pub data: String,
}

impl QrCode {
    /// Create a QR code from text, auto-selecting the smallest version
    /// that fits at the default Quartile error-correction level.
    pub fn new(data: &str) -> Result<Self, QrError> {
        Self::with_ec(data, ErrorCorrection::Quartile)
    }

    /// Create a QR code with a specific error-correction level,
    /// auto-selecting the smallest fitting version.
    pub fn with_ec(data: &str, ec: ErrorCorrection) -> Result<Self, QrError> {
        let code = qrcode::QrCode::with_error_correction_level(data.as_bytes(), ec.to_qrcode())
            .map_err(|_| QrError::DataTooLong(data.len()))?;
        Self::from_qrcode(code, ec, data)
    }

    /// Create with specific options. `version` must be large enough to
    /// hold `data` at the given error-correction level.
    pub fn with_options(
        data: &str,
        ec: ErrorCorrection,
        version: QrVersion,
    ) -> Result<Self, QrError> {
        if !(1..=40).contains(&version.0) {
            return Err(QrError::InvalidVersion(version.0));
        }
        let code = qrcode::QrCode::with_version(
            data.as_bytes(),
            qrcode::Version::Normal(version.0 as i16),
            ec.to_qrcode(),
        )
        .map_err(|_| QrError::DataTooLong(data.len()))?;
        Self::from_qrcode(code, ec, data)
    }

    fn from_qrcode(code: qrcode::QrCode, ec: ErrorCorrection, data: &str) -> Result<Self, QrError> {
        let width = code.width();
        if width == 0 || !(width - 17).is_multiple_of(4) {
            return Err(QrError::EncodeFailed("unexpected symbol size".into()));
        }
        let colors = code.to_colors();
        if colors.len() != width * width {
            return Err(QrError::EncodeFailed("module count mismatch".into()));
        }
        let mut modules = vec![vec![false; width]; width];
        for (i, c) in colors.iter().enumerate() {
            modules[i / width][i % width] = *c == qrcode::types::Color::Dark;
        }
        Ok(Self {
            version: QrVersion(((width - 17) / 4) as u8),
            error_correction: ec,
            modules,
            data: data.to_string(),
        })
    }

    /// Render as ASCII art
    pub fn to_ascii(&self) -> String {
        let mut out = String::new();
        let border = "  ";
        // Top border
        out.push_str(border);
        for _ in 0..self.modules.len() {
            out.push_str("██");
        }
        out.push('\n');

        for row in &self.modules {
            out.push_str(border);
            for &cell in row {
                out.push_str(if cell { "██" } else { "  " });
            }
            out.push('\n');
        }

        // Bottom border
        out.push_str(border);
        for _ in 0..self.modules.len() {
            out.push_str("██");
        }
        out.push('\n');
        out
    }

    /// Render as Unicode block characters
    pub fn to_unicode(&self) -> String {
        let mut out = String::new();
        for row in &self.modules {
            for &cell in row {
                out.push(if cell { '█' } else { ' ' });
            }
            out.push('\n');
        }
        out
    }

    /// Render as matrix of 0/1
    pub fn to_matrix(&self) -> String {
        let mut out = String::new();
        for row in &self.modules {
            for &cell in row {
                out.push(if cell { '1' } else { '0' });
            }
            out.push('\n');
        }
        out
    }

    /// Get module count
    pub fn module_count(&self) -> usize {
        self.modules.len()
    }

    /// Check if a module is dark
    pub fn is_dark(&self, x: usize, y: usize) -> bool {
        if x >= self.modules.len() || y >= self.modules.len() {
            return false;
        }
        self.modules[y][x]
    }
}

// ============================================================================
// QR CODE UTILITIES
// ============================================================================

/// Estimate the smallest QR version that fits `data_len` bytes at the
/// given error-correction level. Returns version 40 (maximum) when the
/// data exceeds capacity.
pub fn estimate_version(data_len: usize, ec: ErrorCorrection) -> QrVersion {
    // Byte-mode capacity depends only on length; zero bytes always encode
    // in byte mode, so this probe is exact for capacity purposes.
    let probe = vec![0u8; data_len];
    for v in 1..=40i16 {
        if qrcode::QrCode::with_version(&probe, qrcode::Version::Normal(v), ec.to_qrcode()).is_ok()
        {
            return QrVersion(v as u8);
        }
    }
    QrVersion(40)
}

/// Validate QR code data
pub fn validate_data(data: &str) -> Result<(), QrError> {
    if data.is_empty() {
        return Err(QrError::EmptyData);
    }
    if data.len() > 4000 {
        return Err(QrError::DataTooLong(data.len()));
    }
    if data
        .chars()
        .any(|c| c.is_control() && c != '\n' && c != '\t')
    {
        return Err(QrError::InvalidChars);
    }
    Ok(())
}

/// Generate WiFi QR code string (WIFI:T:WPA;S:ssid;P:password;;)
pub fn wifi_qr(ssid: &str, password: &str, encryption: &str) -> String {
    format!("WIFI:T:{};S:{};P:{};;", encryption, ssid, password)
}

/// Generate contact QR code (vCard format)
pub fn contact_qr(name: &str, phone: &str, email: &str) -> String {
    format!(
        "BEGIN:VCARD\nVERSION:3.0\nFN:{}\nTEL:{}\nEMAIL:{}\nEND:VCARD",
        name, phone, email
    )
}

/// Generate URL QR code
pub fn url_qr(url: &str) -> String {
    url.to_string()
}

// ============================================================================
// ERRORS
// ============================================================================

#[derive(Debug)]
pub enum QrError {
    EmptyData,
    DataTooLong(usize),
    InvalidChars,
    InvalidVersion(u8),
    EncodeFailed(String),
}

impl fmt::Display for QrError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyData => write!(f, "QR code data is empty"),
            Self::DataTooLong(n) => write!(f, "data too long for QR code: {} bytes", n),
            Self::InvalidChars => write!(f, "invalid characters in QR data"),
            Self::InvalidVersion(v) => write!(f, "invalid QR version: {}", v),
            Self::EncodeFailed(e) => write!(f, "QR encode failed: {}", e),
        }
    }
}
impl std::error::Error for QrError {}

// ============================================================================
// TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_qr_version_size() {
        assert_eq!(QrVersion(1).size(), 21);
        assert_eq!(QrVersion(2).size(), 25);
        assert_eq!(QrVersion(10).size(), 57);
        assert_eq!(QrVersion(40).size(), 177);
    }

    #[test]
    fn test_qr_creation() {
        let qr = QrCode::new("https://example.com").unwrap();
        assert_eq!(qr.module_count(), qr.version.size());
        assert!(qr.version.0 >= 1 && qr.version.0 <= 40);
        assert_eq!(qr.data, "https://example.com");
    }

    #[test]
    fn test_finder_patterns() {
        let qr = QrCode::new("test").unwrap();
        // Top-left finder: center should be dark
        assert!(qr.is_dark(3, 3));
        // Top-right finder
        assert!(qr.is_dark(qr.module_count() - 4, 3));
        // Bottom-left finder
        assert!(qr.is_dark(3, qr.module_count() - 4));
    }

    #[test]
    fn test_ascii_render() {
        let qr = QrCode::new("hello").unwrap();
        let ascii = qr.to_ascii();
        assert!(ascii.contains("██"));
        assert!(ascii.len() > 100);
    }

    #[test]
    fn test_unicode_render() {
        let qr = QrCode::new("hello").unwrap();
        let unicode = qr.to_unicode();
        assert!(unicode.contains('█'));
        assert!(unicode.contains(' '));
    }

    #[test]
    fn test_matrix_render() {
        let qr = QrCode::new("hello").unwrap();
        let matrix = qr.to_matrix();
        assert!(matrix.contains('1'));
        assert!(matrix.contains('0'));
        assert_eq!(matrix.lines().count(), qr.module_count());
    }

    #[test]
    fn test_error_correction() {
        let qr = QrCode::with_options("test", ErrorCorrection::High, QrVersion(1)).unwrap();
        assert_eq!(qr.error_correction, ErrorCorrection::High);
        assert_eq!(qr.error_correction.as_str(), "H");
    }

    #[test]
    fn test_validate_data() {
        assert!(validate_data("hello").is_ok());
        assert!(validate_data("").is_err());
        assert!(validate_data(&"x".repeat(5000)).is_err());
    }

    #[test]
    fn test_wifi_qr() {
        let data = wifi_qr("MyNetwork", "password123", "WPA");
        assert!(data.contains("WIFI:T:WPA"));
        assert!(data.contains("S:MyNetwork"));
        assert!(data.contains("P:password123"));
    }

    #[test]
    fn test_contact_qr() {
        let data = contact_qr("John Doe", "+1234567890", "john@example.com");
        assert!(data.contains("BEGIN:VCARD"));
        assert!(data.contains("FN:John Doe"));
        assert!(data.contains("TEL:+1234567890"));
    }

    #[test]
    fn test_estimate_version() {
        // Small payloads fit version 1 at every EC level.
        assert_eq!(estimate_version(7, ErrorCorrection::High).0, 1);
        // Estimate is monotonic non-decreasing in length.
        let v1 = estimate_version(50, ErrorCorrection::Quartile).0;
        let v2 = estimate_version(500, ErrorCorrection::Quartile).0;
        assert!(v2 >= v1);
        // Oversized input saturates at version 40.
        assert_eq!(estimate_version(5000, ErrorCorrection::Low).0, 40);
        // Estimate agrees with actual encoding for byte-mode data
        // (non-ASCII forces byte mode, matching the zero-byte probe).
        let data = "é".repeat(100); // 200 bytes, byte mode
        let est = estimate_version(data.len(), ErrorCorrection::Medium);
        let qr = QrCode::with_ec(&data, ErrorCorrection::Medium).unwrap();
        assert_eq!(qr.version, est);
    }

    #[test]
    fn test_version_grows_with_data() {
        let small = QrCode::new("hi").unwrap();
        let big = QrCode::new(&"x".repeat(500)).unwrap();
        assert!(big.version.0 > small.version.0);
        assert_eq!(big.module_count(), big.version.size());
    }

    #[test]
    fn test_too_much_data_errors() {
        let huge = "x".repeat(10_000);
        assert!(QrCode::new(&huge).is_err());
        assert!(QrCode::with_options("test", ErrorCorrection::High, QrVersion(1)).is_ok());
        assert!(QrCode::with_options(&huge, ErrorCorrection::Low, QrVersion(40)).is_err());
    }

    #[test]
    fn test_invalid_version_errors() {
        assert!(QrCode::with_options("x", ErrorCorrection::Low, QrVersion(0)).is_err());
        assert!(QrCode::with_options("x", ErrorCorrection::Low, QrVersion(41)).is_err());
    }
}
