//! Helpers for uploaded PDF reports.

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};

/// Maximum size of an uploaded PDF report (decoded).
pub const MAX_PDF_SIZE_BYTES: usize = 5 * 1024 * 1024;

/// Decode and validate a URL-safe base64 encoded PDF file.
pub fn decode_pdf(base64: &str) -> Result<Vec<u8>, String> {
    // Reject oversized files before decoding (4 base64 chars = 3 bytes)
    if base64.len() / 4 * 3 > MAX_PDF_SIZE_BYTES + 3 {
        return Err(too_large());
    }
    let bytes = URL_SAFE_NO_PAD
        .decode(base64.trim_end_matches('='))
        .map_err(|e| format!("Invalid base64 data for PDF file: {}", e))?;
    if bytes.len() > MAX_PDF_SIZE_BYTES {
        return Err(too_large());
    }
    if !bytes.starts_with(b"%PDF-") {
        return Err("Uploaded file is not a PDF".into());
    }
    Ok(bytes)
}

fn too_large() -> String {
    format!(
        "PDF file is too large (max {} MiB)",
        MAX_PDF_SIZE_BYTES / 1024 / 1024
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_valid_pdf() {
        let encoded = URL_SAFE_NO_PAD.encode(b"%PDF-1.4 test");
        assert_eq!(decode_pdf(&encoded).unwrap(), b"%PDF-1.4 test");
    }

    #[test]
    fn reject_non_pdf() {
        let encoded = URL_SAFE_NO_PAD.encode(b"hello world");
        assert!(decode_pdf(&encoded).is_err());
    }

    #[test]
    fn reject_invalid_base64() {
        assert!(decode_pdf("!!!").is_err());
    }

    #[test]
    fn reject_too_large() {
        let mut data = b"%PDF-".to_vec();
        data.resize(MAX_PDF_SIZE_BYTES + 1, 0);
        let encoded = URL_SAFE_NO_PAD.encode(&data);
        assert!(decode_pdf(&encoded).is_err());
    }
}
