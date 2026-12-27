use proptest::prelude::*;

use super::{AreaCodeError, LocalGovernmentCode, PREFECTURES};

#[test]
fn a_six_digit_code_is_read_when_its_check_digit_is_right() {
    // Published codes: Sapporo, Chiyoda, the Tokyo Metropolis and Naha.
    for (written, kept) in [
        ("011002", "01100"),
        ("131016", "13101"),
        ("130001", "13000"),
        ("472018", "47201"),
    ] {
        let code = LocalGovernmentCode::parse(written).unwrap();
        assert_eq!(code.as_str(), kept);
        assert_eq!(code.with_check_digit(), written);
    }
}

#[test]
fn a_wrong_check_digit_is_refused() {
    assert_eq!(
        LocalGovernmentCode::parse("131017"),
        Err(AreaCodeError::CheckDigit)
    );
    assert_eq!(
        LocalGovernmentCode::parse("011003"),
        Err(AreaCodeError::CheckDigit)
    );
}

#[test]
fn a_five_digit_code_is_read_without_a_check_digit() {
    let code: LocalGovernmentCode = "13101".parse().unwrap();
    assert_eq!(code.to_string(), "13101");
    assert_eq!(code.with_check_digit(), "131016");
}

#[test]
fn anything_else_is_refused() {
    for refused in [
        "",
        "1310",
        "1310161",
        "13a01",
        "１３１０１",
        "13101 ",
        "-3101",
    ] {
        assert_eq!(
            LocalGovernmentCode::parse(refused),
            Err(AreaCodeError::Form),
            "{refused:?}"
        );
    }
}

#[test]
fn a_code_knows_its_prefecture() {
    let chiyoda = LocalGovernmentCode::parse("13101").unwrap();
    let prefecture = chiyoda.prefecture().unwrap();
    assert_eq!(prefecture.code, "13");
    assert_eq!(prefecture.name_ja, "東京都");
    assert_eq!(prefecture.name_en, "Tokyo");
    assert!(!chiyoda.is_prefecture());
    assert!(LocalGovernmentCode::parse("13000").unwrap().is_prefecture());
}

#[test]
fn a_code_outside_the_prefectures_has_no_prefecture() {
    assert_eq!(
        LocalGovernmentCode::parse("00100").unwrap().prefecture(),
        None
    );
    assert_eq!(
        LocalGovernmentCode::parse("48100").unwrap().prefecture(),
        None
    );
    assert_eq!(
        LocalGovernmentCode::parse("99999").unwrap().prefecture(),
        None
    );
}

#[test]
fn the_prefecture_table_is_in_code_order_and_complete() {
    for (index, prefecture) in PREFECTURES.iter().enumerate() {
        assert_eq!(prefecture.code, format!("{:02}", index + 1));
        assert!(prefecture.name_ja.ends_with(['都', '道', '府', '県']));
        assert!(prefecture.name_en.is_ascii());
    }
    assert_eq!(PREFECTURES[0].name_en, "Hokkaido");
    assert_eq!(PREFECTURES[46].name_ja, "沖縄県");
}

proptest! {
    #[test]
    fn every_five_digit_code_round_trips_through_its_six_digit_form(number in 0u32..100_000) {
        let five = format!("{number:05}");
        let code = LocalGovernmentCode::parse(&five).unwrap();
        let six = code.with_check_digit();
        prop_assert_eq!(six.len(), 6);
        prop_assert_eq!(LocalGovernmentCode::parse(&six).unwrap(), code);
    }

    #[test]
    fn exactly_one_check_digit_is_accepted(number in 0u32..100_000) {
        let five = format!("{number:05}");
        let accepted = (0..10)
            .filter(|digit| LocalGovernmentCode::parse(&format!("{five}{digit}")).is_ok())
            .count();
        prop_assert_eq!(accepted, 1);
    }
}
