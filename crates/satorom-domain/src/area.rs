//! Administrative areas of Japan.
//!
//! An area is a reference for finding places, not an owner of them: a place
//! lies in a municipality whoever published or observed it.

use std::fmt;
use std::str::FromStr;

#[cfg(test)]
mod tests;

/// The code of a local government of Japan (全国地方公共団体コード).
///
/// The code has five digits: two for the prefecture and three for the
/// municipality, which are `000` for the prefecture itself. In writing it
/// often carries a sixth, check digit. Both forms are read; the five digits
/// are what is kept.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LocalGovernmentCode(String);

impl LocalGovernmentCode {
    /// Reads a code of five digits, or of six digits with a valid check digit.
    ///
    /// # Errors
    ///
    /// Returns [`AreaCodeError::Form`] when the text is not five or six ASCII
    /// digits, and [`AreaCodeError::CheckDigit`] when the sixth digit is not
    /// the check digit of the other five.
    pub fn parse(text: &str) -> Result<Self, AreaCodeError> {
        if !matches!(text.len(), 5 | 6) || !text.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(AreaCodeError::Form);
        }
        let (code, check) = text.split_at(5);
        if !check.is_empty() && check != check_digit(code).to_string() {
            return Err(AreaCodeError::CheckDigit);
        }
        Ok(Self(code.to_owned()))
    }

    /// The five digits of the code.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The code in its six-digit form, with the check digit.
    #[must_use]
    pub fn with_check_digit(&self) -> String {
        format!("{}{}", self.0, check_digit(&self.0))
    }

    /// Whether the code names a prefecture itself and not a municipality.
    #[must_use]
    pub fn is_prefecture(&self) -> bool {
        self.0.ends_with("000")
    }

    /// The prefecture of the code, when its first two digits name one.
    #[must_use]
    pub fn prefecture(&self) -> Option<&'static Prefecture> {
        let number: usize = self.0.get(..2)?.parse().ok()?;
        PREFECTURES.get(number.checked_sub(1)?)
    }
}

impl fmt::Display for LocalGovernmentCode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl FromStr for LocalGovernmentCode {
    type Err = AreaCodeError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::parse(text)
    }
}

/// The check digit of a five-digit code.
///
/// The digits are weighted 6, 5, 4, 3, 2 and summed. The check digit is the
/// last digit of eleven minus the remainder of the sum divided by eleven.
fn check_digit(code: &str) -> u32 {
    let sum: u32 = code
        .bytes()
        .zip([6, 5, 4, 3, 2])
        .map(|(b, w)| u32::from(b - b'0') * w)
        .sum();
    (11 - sum % 11) % 10
}

/// Why a local government code was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum AreaCodeError {
    /// The text is not five or six ASCII digits.
    #[error("a local government code has five digits, or six with its check digit")]
    Form,
    /// The sixth digit is not the check digit of the other five.
    #[error("the check digit of the local government code is wrong")]
    CheckDigit,
}

/// One of the 47 prefectures of Japan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Prefecture {
    /// The two-digit code of the prefecture.
    pub code: &'static str,
    /// The name in Japanese.
    pub name_ja: &'static str,
    /// The name in English, in its common short form.
    pub name_en: &'static str,
}

const fn prefecture(
    code: &'static str,
    name_ja: &'static str,
    name_en: &'static str,
) -> Prefecture {
    Prefecture {
        code,
        name_ja,
        name_en,
    }
}

/// The prefectures in the order of their codes (JIS X 0401).
pub const PREFECTURES: [Prefecture; 47] = [
    prefecture("01", "北海道", "Hokkaido"),
    prefecture("02", "青森県", "Aomori"),
    prefecture("03", "岩手県", "Iwate"),
    prefecture("04", "宮城県", "Miyagi"),
    prefecture("05", "秋田県", "Akita"),
    prefecture("06", "山形県", "Yamagata"),
    prefecture("07", "福島県", "Fukushima"),
    prefecture("08", "茨城県", "Ibaraki"),
    prefecture("09", "栃木県", "Tochigi"),
    prefecture("10", "群馬県", "Gunma"),
    prefecture("11", "埼玉県", "Saitama"),
    prefecture("12", "千葉県", "Chiba"),
    prefecture("13", "東京都", "Tokyo"),
    prefecture("14", "神奈川県", "Kanagawa"),
    prefecture("15", "新潟県", "Niigata"),
    prefecture("16", "富山県", "Toyama"),
    prefecture("17", "石川県", "Ishikawa"),
    prefecture("18", "福井県", "Fukui"),
    prefecture("19", "山梨県", "Yamanashi"),
    prefecture("20", "長野県", "Nagano"),
    prefecture("21", "岐阜県", "Gifu"),
    prefecture("22", "静岡県", "Shizuoka"),
    prefecture("23", "愛知県", "Aichi"),
    prefecture("24", "三重県", "Mie"),
    prefecture("25", "滋賀県", "Shiga"),
    prefecture("26", "京都府", "Kyoto"),
    prefecture("27", "大阪府", "Osaka"),
    prefecture("28", "兵庫県", "Hyogo"),
    prefecture("29", "奈良県", "Nara"),
    prefecture("30", "和歌山県", "Wakayama"),
    prefecture("31", "鳥取県", "Tottori"),
    prefecture("32", "島根県", "Shimane"),
    prefecture("33", "岡山県", "Okayama"),
    prefecture("34", "広島県", "Hiroshima"),
    prefecture("35", "山口県", "Yamaguchi"),
    prefecture("36", "徳島県", "Tokushima"),
    prefecture("37", "香川県", "Kagawa"),
    prefecture("38", "愛媛県", "Ehime"),
    prefecture("39", "高知県", "Kochi"),
    prefecture("40", "福岡県", "Fukuoka"),
    prefecture("41", "佐賀県", "Saga"),
    prefecture("42", "長崎県", "Nagasaki"),
    prefecture("43", "熊本県", "Kumamoto"),
    prefecture("44", "大分県", "Oita"),
    prefecture("45", "宮崎県", "Miyazaki"),
    prefecture("46", "鹿児島県", "Kagoshima"),
    prefecture("47", "沖縄県", "Okinawa"),
];

/// A local government area as places refer to it: its code and its name.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Area {
    /// The code of the area.
    pub code: LocalGovernmentCode,
    /// The name of the area in Japanese, as its source wrote it.
    pub name: String,
}
