//! Hygiene for text that arrives from outside the platform.
//!
//! Names and addresses come from datasets and, later, from people. Before the
//! platform keeps such text it removes what can only harm a reader: control
//! characters, characters that reorder the text on screen, and stray
//! whitespace. Escaping for HTML is a separate duty and belongs to the view.

#[cfg(test)]
mod tests;

/// Why a piece of text was refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TextError {
    /// Nothing is left once the text is cleaned.
    #[error("the text is empty")]
    Empty,
    /// Something is left, but it says nothing: characters that nobody can see,
    /// or signs alone.
    #[error("the text holds no letter and no digit")]
    NoLetterOrDigit,
    /// The cleaned text is longer than the field allows.
    #[error("the text has {found} characters, more than the {max} allowed")]
    TooLong {
        /// The longest text that the field accepts, in characters.
        max: usize,
        /// The length of the cleaned text, in characters.
        found: usize,
    },
}

/// Cleans a single line of text and checks its length.
///
/// Control characters and bidirectional formatting characters are removed.
/// Every run of whitespace, including the ideographic space that Japanese
/// datasets use, becomes one space, and the ends are trimmed.
///
/// # Errors
///
/// Returns [`TextError::Empty`] when nothing is left,
/// [`TextError::NoLetterOrDigit`] when what is left holds neither a letter nor
/// a digit of any script, and [`TextError::TooLong`] when more than
/// `max_chars` characters are left.
pub fn clean_line(input: &str, max_chars: usize) -> Result<String, TextError> {
    let mut cleaned = String::with_capacity(input.len());
    let mut pending_space = false;
    for character in input.chars() {
        if character.is_whitespace() {
            pending_space = true;
        } else if character.is_control() || is_bidi_format(character) {
            // Dropped without leaving a gap.
        } else {
            if pending_space && !cleaned.is_empty() {
                cleaned.push(' ');
            }
            pending_space = false;
            cleaned.push(character);
        }
    }
    if cleaned.is_empty() {
        return Err(TextError::Empty);
    }
    // A list of the characters that do not show would never be complete, so
    // the rule asks for what does show.
    if !cleaned.chars().any(char::is_alphanumeric) {
        return Err(TextError::NoLetterOrDigit);
    }
    let found = cleaned.chars().count();
    if found > max_chars {
        return Err(TextError::TooLong {
            max: max_chars,
            found,
        });
    }
    Ok(cleaned)
}

/// Cleans a single line of text that may be left out. A blank input is no value
/// at all, and so is text without a letter or digit, such as a dash for "none".
///
/// # Errors
///
/// Returns [`TextError::TooLong`] as [`clean_line`] does.
pub fn clean_optional_line(input: &str, max_chars: usize) -> Result<Option<String>, TextError> {
    match clean_line(input, max_chars) {
        Ok(cleaned) => Ok(Some(cleaned)),
        Err(TextError::Empty | TextError::NoLetterOrDigit) => Ok(None),
        Err(error) => Err(error),
    }
}

/// Whether a character only changes the direction in which text is laid out.
///
/// Such characters let a string look different from what it contains.
#[must_use]
pub fn is_bidi_format(character: char) -> bool {
    matches!(
        character,
        '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
    )
}
