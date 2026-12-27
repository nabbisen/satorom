//! Decoding: from the bytes of a file to text.
//!
//! Japanese public bodies publish CSV files in two encodings: UTF-8, usually
//! with a byte order mark, and `Shift_JIS` in its Windows form (CP932). A file
//! does not say which one it uses, so the encoding is found out from the
//! bytes. Decoding is strict: a file that is valid in neither encoding is
//! refused, because a replaced character in a name or an address would be
//! shown to people as if the source had written it.

use encoding_rs::SHIFT_JIS;

#[cfg(test)]
mod tests;

/// The encoding in which a file was found to be written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encoding {
    /// UTF-8, with or without a byte order mark.
    Utf8,
    /// `Shift_JIS` in its Windows form, also known as CP932 or Windows-31J.
    ShiftJis,
}

impl Encoding {
    /// The name of the encoding.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Utf8 => "UTF-8",
            Self::ShiftJis => "Shift_JIS (CP932)",
        }
    }
}

/// Decodes the bytes of a file.
///
/// A file that starts with the UTF-8 byte order mark, or that is valid UTF-8,
/// is read as UTF-8. Any other file is read as `Shift_JIS`.
///
/// # Errors
///
/// Returns a [`DecodeError`] when the file is valid in neither encoding, or
/// is written in UTF-16.
pub fn decode(bytes: &[u8]) -> Result<(String, Encoding), DecodeError> {
    const UTF8_MARK: &[u8] = &[0xEF, 0xBB, 0xBF];
    if bytes.starts_with(&[0xFF, 0xFE]) || bytes.starts_with(&[0xFE, 0xFF]) {
        return Err(DecodeError::Utf16);
    }
    if let Some(rest) = bytes.strip_prefix(UTF8_MARK) {
        return match std::str::from_utf8(rest) {
            Ok(text) => Ok((text.to_owned(), Encoding::Utf8)),
            Err(_) => Err(DecodeError::Unreadable),
        };
    }
    if let Ok(text) = std::str::from_utf8(bytes) {
        return Ok((text.to_owned(), Encoding::Utf8));
    }
    match SHIFT_JIS.decode_without_bom_handling_and_without_replacement(bytes) {
        Some(text) => Ok((text.into_owned(), Encoding::ShiftJis)),
        None => Err(DecodeError::Unreadable),
    }
}

/// Why a file could not be decoded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum DecodeError {
    /// The file is valid neither as UTF-8 nor as `Shift_JIS`.
    #[error("the file is neither valid UTF-8 nor valid Shift_JIS (CP932)")]
    Unreadable,
    /// The file is written in UTF-16, which spreadsheet programs call "Unicode text".
    #[error("the file is UTF-16; save it as CSV in UTF-8 instead")]
    Utf16,
}
