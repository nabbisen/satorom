use super::{DecodeError, Encoding, decode};

/// 「公衆トイレ」 in `Shift_JIS`.
const TOILET_SHIFT_JIS: &[u8] = &[0x8C, 0xF6, 0x8F, 0x4F, 0x83, 0x67, 0x83, 0x43, 0x83, 0x8C];

#[test]
fn utf_8_is_read_with_and_without_its_mark() {
    assert_eq!(
        decode("名称,公衆トイレ".as_bytes()),
        Ok(("名称,公衆トイレ".to_owned(), Encoding::Utf8))
    );
    let mut marked = vec![0xEF, 0xBB, 0xBF];
    marked.extend_from_slice("名称".as_bytes());
    assert_eq!(decode(&marked), Ok(("名称".to_owned(), Encoding::Utf8)));
}

#[test]
fn shift_jis_is_recognized_when_the_bytes_are_not_utf_8() {
    assert_eq!(
        decode(TOILET_SHIFT_JIS),
        Ok(("公衆トイレ".to_owned(), Encoding::ShiftJis))
    );
}

#[test]
fn characters_of_the_windows_form_of_shift_jis_are_read() {
    // 「①」 and 「髙」 are outside JIS X 0208 and common in municipal files.
    assert_eq!(
        decode(&[0x87, 0x40]),
        Ok(("①".to_owned(), Encoding::ShiftJis))
    );
    assert_eq!(
        decode(&[0xFB, 0xFC]),
        Ok(("髙".to_owned(), Encoding::ShiftJis))
    );
}

#[test]
fn plain_ascii_and_an_empty_file_are_utf_8() {
    assert_eq!(decode(b"ID,NO"), Ok(("ID,NO".to_owned(), Encoding::Utf8)));
    assert_eq!(decode(b""), Ok((String::new(), Encoding::Utf8)));
}

#[test]
fn bytes_that_are_valid_in_neither_encoding_are_refused() {
    // A lead byte of Shift_JIS without its trail byte.
    assert_eq!(decode(&[0x8C]), Err(DecodeError::Unreadable));
    // A UTF-8 mark followed by bytes that are not UTF-8: not read as Shift_JIS.
    let mut marked = vec![0xEF, 0xBB, 0xBF];
    marked.extend_from_slice(TOILET_SHIFT_JIS);
    assert_eq!(decode(&marked), Err(DecodeError::Unreadable));
}

#[test]
fn utf_16_is_refused_with_advice() {
    assert_eq!(decode(&[0xFF, 0xFE, 0x0D, 0x54]), Err(DecodeError::Utf16));
    assert_eq!(decode(&[0xFE, 0xFF, 0x54, 0x0D]), Err(DecodeError::Utf16));
    assert_eq!(
        DecodeError::Utf16.to_string(),
        "the file is UTF-16; save it as CSV in UTF-8 instead"
    );
}

#[test]
fn the_encodings_have_names_for_the_operator() {
    assert_eq!(Encoding::Utf8.name(), "UTF-8");
    assert_eq!(Encoding::ShiftJis.name(), "Shift_JIS (CP932)");
}
